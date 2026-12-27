//! Conditional phase stability using the actual length distribution.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval};
use fchem_polymer::Mwd;
use fchem_rung_meso::cli::json::interval_json;
use fchem_rung_meso::migration::phase_tpd::MAX_BOXES;
use fchem_rung_meso::migration::solution::phases::{Distribution, PhasePair};
use fchem_rung_meso::migration::solution::{
    Chain, FixedShape, SeparationLimit, Solution, Stability, Trial,
};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem polymer solution FILE|- --segment-g-mol MASS --solvent-segments N --polymer-volume PHI --chi LOW[..HIGH] [--locate-limit WIDTH | --phases] --source TEXT";
pub(crate) const FLAGS: &[(&str, usize)] = &[
    ("--segment-g-mol", 1),
    ("--solvent-segments", 1),
    ("--polymer-volume", 1),
    ("--chi", 1),
    ("--locate-limit", 1),
    ("--phases", 0),
    ("--source", 1),
];

const CHECK: &str = "Check the calibration and chain masses. Equilibrate this feed at the stated temperature and pressure and measure the composition and chain distribution of each phase.";
const LIMITS: &[&str] = &[
    "Only the stated Flory-Huggins model at the supplied conditions. The calibration label cannot establish absolute chain masses or the interaction.",
    "mode_share is the share of a small increase in polymer volume in the direction of least curvature. Positive curvature alone cannot establish global stability.",
    "A trial lowers the energy relative to the feed tangent. Its composition gives neither the final phases nor their amounts.",
];

fn usage(reason: impl Into<String>) -> Refused {
    Refused::usage(reason, format!("Usage: {USAGE}"))
}

fn number(s: &str, name: &str) -> Result<Rational, Refused> {
    s.parse::<Rational>().map_err(|e| {
        if e.code.as_str() == "FCHEM-NUM-OVERFLOW" {
            Refused::typed(
                e.code.as_str(),
                format!("{name} exceeds the exact number range"),
                "Supply fewer digits.",
            )
        } else {
            usage(format!("{name} needs a number, got {s:?}"))
        }
    })
}

fn measurement(e: fchem_elements::Refusal) -> Refused {
    let mut refusal = super::arithmetic(e);
    refusal.deciding = Some(CHECK.to_owned());
    refusal
}

pub(crate) enum Request {
    Stability,
    Locate(Rational),
    Phases,
}

pub(crate) fn read(args: &[String]) -> Result<(Solution, &str, Request), Refused> {
    let mut values = BTreeMap::new();
    let mut flags = args.iter();
    while let Some(word) = flags.next() {
        let key = word.as_str();
        let Some(&(_, arity)) = FLAGS.iter().find(|(k, _)| *k == key) else {
            return Err(usage(format!("unknown option {key}")));
        };
        let value: &str = if arity == 0 {
            ""
        } else {
            flags
                .next()
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| usage(format!("{key} lacks a value")))?
        };
        if values.insert(key, value).is_some() {
            return Err(usage(format!("{key} is given twice")));
        }
    }
    let required = |key: &str| {
        values
            .get(key)
            .copied()
            .ok_or_else(|| usage(format!("{key} is missing")))
    };
    let source = required("--source")?;
    if source.trim().is_empty() || source.len() > 4096 || source.chars().any(char::is_control) {
        return Err(usage(
            "state the origin and conditions of the segment sizes and interaction in one line of up to 4096 bytes",
        ));
    }
    let chi = match required("--chi")?.split_once("..") {
        Some((lo, hi)) => RationalInterval::new(number(lo, "lower chi")?, number(hi, "upper chi")?)
            .map_err(|_| usage("give --chi as LOW..HIGH in increasing order"))?,
        None => RationalInterval::point(number(required("--chi")?, "--chi")?),
    };
    let phases = values.contains_key("--phases");
    if phases && (values.contains_key("--locate-limit") || chi.lo() != chi.hi()) {
        return Err(usage(
            "--phases needs one chi and cannot be combined with --locate-limit",
        ));
    }
    let width = values
        .get("--locate-limit")
        .map(|v| number(v, "--locate-limit"))
        .transpose()?;
    if width.is_some_and(|w| w <= Rational::ZERO || chi.lo() == chi.hi()) {
        return Err(usage(
            "--locate-limit needs a positive absolute width and --chi LOW..HIGH with LOW < HIGH",
        ));
    }
    let get = |k: &str| number(required(k)?, k);
    let model = Solution {
        segment_g_mol: get("--segment-g-mol")?,
        solvent_segments: get("--solvent-segments")?,
        polymer_volume: get("--polymer-volume")?,
        chi,
    };
    // Source capture also calls read(). Refuse an impossible feed before
    // waiting on a pipe or letting a missing file mask the domain error.
    model.validate_feed().map_err(measurement)?;
    let request = if phases {
        Request::Phases
    } else {
        width.map_or(Request::Stability, Request::Locate)
    };
    Ok((model, source, request))
}

fn input(model: Solution, trace: &Mwd, standard: &str, source: &str) -> String {
    format!(
        r#"{{"polymer_volume":"{}","segment_g_mol":"{}","solvent_segments":"{}","chi":{},"source":{},"basis":"{}","calibration":{},"mn_g_mol":"{}","mw_g_mol":"{}"}}"#,
        model.polymer_volume,
        model.segment_g_mol,
        model.solvent_segments,
        super::pair(model.chi),
        json::string(source),
        trace.basis().name(),
        json::string(standard),
        trace.mn().lo(),
        trace.mw().lo(),
    )
}

fn witness(t: &Trial) -> String {
    format!(
        r#"{{"solvent_volume":"{}","tpd":{}}}"#,
        t.composition.fractions()[0],
        interval_json(t.distance, "kT/site"),
    )
}

fn distribution(d: &Distribution) -> String {
    format!(
        r#""in_poor":{},"in_rich":{},"sent_to_rich":{}"#,
        interval_json(d.in_poor, "1"),
        interval_json(d.in_rich, "1"),
        interval_json(d.sent_to_rich, "1"),
    )
}

fn phases(pair: &PhasePair, feed_boxes: usize) -> String {
    format!(
        concat!(
            r#","phases":{{"rich_share":{},"polymer_in_poor":{},"polymer_in_rich":{},"#,
            r#""solvent":{{{}}},"energy_decrease":{},"feed_boxes":{},"phase_boxes":{}}}"#,
        ),
        interval_json(pair.rich_share, "1"),
        interval_json(pair.polymer[0], "1"),
        interval_json(pair.polymer[1], "1"),
        distribution(&pair.solvent),
        interval_json(pair.energy_decrease, "kT/site"),
        feed_boxes,
        pair.boxes_checked,
    )
}

fn rows(chains: &[Chain], trial: Option<&Trial>, pair: Option<&PhasePair>) -> String {
    chains
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let trial_volume = trial.map_or_else(String::new, |t| {
                format!(r#","trial_volume":"{}""#, t.composition.fractions()[i + 1])
            });
            let columns = pair.map_or_else(String::new, |pair| {
                format!(",{}", distribution(&pair.chains[i]))
            });
            format!(
                r#"{{"mass_g_mol":"{}","segments":"{}","volume":"{}","mode_share":"{}"{trial_volume}{columns}}}"#,
                c.mass_g_mol, c.segments, c.volume, c.mode_share
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn bracket(result: &SeparationLimit, width: Rational, feed: &str) -> String {
    let mut limitations = LIMITS.to_vec();
    limitations.extend([
        "The lower endpoint covers every redistribution at that chi and below. The trial is evaluated at splits_from_chi and has strictly negative tangent-plane distance there.",
        "Use the exact JSON fractions for close endpoints. The bracket describes interaction in this model, with no inference of cloud temperature or phase compositions.",
    ]);
    format!(
        r#"{{"schema":"fchem.polymer-solution-limit.v1","verdict":"bracketed","stable_through_chi":"{}","splits_from_chi":"{}","requested_width":"{width}","spinodal_chi":"{}","bisections":{},"boxes_checked":{},"feed":{feed},"chains":[{}],"trial":{},"limitations":{}}}"#,
        result.stable_through,
        result.splits_from,
        result.spinodal_chi,
        result.bisections,
        result.boxes_checked,
        rows(&result.chains, Some(&result.trial), None),
        witness(&result.trial),
        json::strings(&limitations),
    )
}

fn output(
    result: &Stability,
    chi: RationalInterval,
    feed: &str,
    pair: Option<&PhasePair>,
) -> String {
    let fixed = match result.fixed_shape {
        FixedShape::Stable => "stable",
        FixedShape::Splits => "splits",
        FixedShape::Undecided => "undecided",
    };
    let local = if chi.hi() < result.spinodal_chi {
        "positive"
    } else if chi.lo() > result.spinodal_chi {
        "negative"
    } else if chi.lo() == chi.hi() {
        "zero"
    } else {
        "includes-zero"
    };
    let (verdict, trial) = match &result.trial {
        Some(t) => ("splits", witness(t)),
        None => ("stable", "null".to_owned()),
    };
    let rows = rows(&result.chains, result.trial.as_ref(), pair);
    let mut limitations = LIMITS.to_vec();
    let (schema, extra) = if let Some(split) = pair {
        limitations.extend([
            "The common tangent supports every composition in this model. Volumes are fractions. rich_share is the part of the feed in the polymer-rich phase.",
            "in_poor and in_rich are concentrations within each phase. sent_to_rich is the part of that species delivered to the rich phase. No measured partition or uptake is inferred.",
        ]);
        (
            "fchem.polymer-solution-phases.v1",
            phases(split, result.boxes_checked),
        )
    } else {
        ("fchem.polymer-solution.v1", String::new())
    };
    format!(
        concat!(
            r#"{{"schema":"{}","verdict":"{}","fixed_shape":"{}","local_curvature":"{}","#,
            r#""spinodal_chi":"{}","fixed_shape_spinodal_chi":"{}","feed":{},"chains":[{}],"trial":{}{},"limitations":{}}}"#,
        ),
        schema,
        verdict,
        fixed,
        local,
        result.spinodal_chi,
        result.fixed_shape_spinodal_chi,
        feed,
        rows,
        trial,
        extra,
        json::strings(&limitations),
    )
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let Some((path, flags)) = args.split_first() else {
        return Err(usage("expected a GPC trace"));
    };
    if path.starts_with("--") {
        return Err(usage(format!("unknown option {path}")));
    }
    let (model, source, request) = read(flags)?;
    let (mwd, standard) = super::read_mwd(path, sources, USAGE)?;
    let feed = input(model, &mwd, standard, source);
    let (result, pair) = match request {
        Request::Locate(width) => {
            let result = model
                .separation_limit(&mwd, width, MAX_BOXES)
                .map_err(measurement)?;
            return Ok(bracket(&result, width, &feed));
        }
        Request::Phases => {
            let answer = model.phases(&mwd, MAX_BOXES).map_err(measurement)?;
            (answer.stability, answer.pair)
        }
        Request::Stability => (model.stability(&mwd, MAX_BOXES).map_err(measurement)?, None),
    };
    Ok(output(&result, model.chi, &feed, pair.as_ref()))
}
