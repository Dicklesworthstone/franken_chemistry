//! Size the same two feeds against one or more independent heating windows.

use std::collections::BTreeMap;

use fchem_rung_meso::melt_window::recipes::{Band, Coverage, Duty, MAX_WINDOWS, Minimum, Scale};

use super::{MEASUREMENT, PairUnits, group, heat, label, number, pure};
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;
use fchem_rung_network::digits;

pub(crate) const USAGE: &str = "fchem meso melt-recipes --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G --batch-g G --step-g G --error-g G --window COLD_K HOT_K MIN_J_G [--window ...] --source TEXT";

// Keep --window groups in request order, including in the passport.
// The per-setting example reports the minima in precisely that order.
pub(crate) const FLAGS: &[(&str, usize)] = &[
    ("--first", 4),
    ("--second", 4),
    ("--batch-g", 1),
    ("--step-g", 1),
    ("--error-g", 1),
    ("--source", 1),
];

const LIMITS: &[&str] = &[
    "Weigh the first feed in whole steps from low to high inclusive. The second gets the remaining steps. Each mass can vary independently by the stated error. Both must stay nonnegative.",
    "Covers means every allowed weighing supplies every requested minimum. Can-miss means at least one weighing falls short. Unresolved leaves a numerical tie open.",
    "Each example uses the middle setting rounded down. Its minima follow the input windows. The worst weighings can differ. Do not add them.",
    "Equilibrium melting in J/g of actual combined feeds. One ideal liquid or separate pure feeds, pure crystals, fixed pressure and constant heats. No allowance for uncertain pure properties or model error.",
    "Independent heating windows. No sensible heat, shell, rate, recharge or cooling claim. Check the chosen composition by matched heating scans and phase measurements.",
];

fn wrong(reason: impl Into<String>) -> Refused {
    Refused::usage(reason, format!("Usage: {USAGE}"))
}

fn local(error: Refused) -> Refused {
    if error.exit == 1 && error.code == "FCHEM-IO-SCHEMA-INVALID" {
        wrong(error.what)
    } else {
        error
    }
}

fn status(c: Coverage) -> &'static str {
    match c {
        Coverage::Covers => "covers",
        Coverage::CanMiss => "can-miss",
        Coverage::Unresolved => "unresolved",
    }
}

fn duty(d: &Duty) -> String {
    format!(
        r#"{{"cold_k":"{}","hot_k":"{}","minimum_j_g":"{}"}}"#,
        digits(d.cold_k),
        digits(d.hot_k),
        digits(d.minimum_j_g),
    )
}

fn minimum(m: &Minimum) -> String {
    format!(
        r#"{{"pooled":"{}","separate":"{}","pooled_j_g":{},"separate_j_g":"{}"}}"#,
        status(m.pooled),
        status(m.separate),
        heat(m.pooled_j_g),
        digits(m.separate_j_g),
    )
}

fn band(b: &Band) -> String {
    let e = &b.example;
    let minima = e.minima.iter().map(minimum).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            r#"{{"low":{},"high":{},"pooled":"{}","separate":"{}","#,
            r#""example":{{"tick":{},"first_g":"{}","second_g":"{}","#,
            r#""first_share":{{"lo":"{}","hi":"{}"}},"minima":[{}]}}}}"#,
        ),
        b.low,
        b.high,
        status(b.pooled),
        status(b.separate),
        e.tick,
        digits(e.first_g),
        digits(e.second_g),
        digits(e.first_share.lo()),
        digits(e.first_share.hi()),
        minima,
    )
}

pub(crate) fn search(mut args: &[String], _sources: &Sources) -> Outcome {
    let mut given = BTreeMap::new();
    let mut windows = Vec::new();
    let mut units = PairUnits::default();
    while let Some((key, rest)) = args.split_first() {
        let count = if key == "--window" {
            3
        } else {
            FLAGS
                .iter()
                .find(|(flag, _)| *flag == key.as_str())
                .map(|(_, n)| *n)
                .ok_or_else(|| wrong(format!("unknown option {key}")))?
        };
        let (values, tail) = rest
            .split_at_checked(count)
            .filter(|(fields, _)| !fields.iter().any(|w| w.starts_with("--")))
            .ok_or_else(|| {
                wrong(format!(
                    "expected {count} {} after {key}",
                    if count == 1 { "value" } else { "values" }
                ))
            })?;
        if key == "--window" {
            if windows.len() == MAX_WINDOWS {
                return Err(wrong(format!("give at most {MAX_WINDOWS} heating windows")));
            }
            let [cold, hot, minimum] = values else {
                return Err(Refused::internal("inconsistent option width for --window"));
            };
            let index = windows.len() + 1;
            windows.push(Duty {
                cold_k: units
                    .kelvin(cold, &format!("--window #{index} cold endpoint in K"))
                    .map_err(local)?,
                hot_k: units
                    .kelvin(hot, &format!("--window #{index} hot endpoint in K"))
                    .map_err(local)?,
                minimum_j_g: units
                    .energy_per_gram(
                        minimum,
                        &format!("--window #{index} minimum in J/g of combined feeds"),
                    )
                    .map_err(local)?,
            });
        } else if given.insert(key.as_str(), values).is_some() {
            return Err(wrong(format!("{key} is given twice")));
        }
        args = tail;
    }
    if windows.is_empty() {
        return Err(wrong("give at least one --window COLD_K HOT_K MIN_J_G"));
    }
    let (a, first) = units
        .component("--first", group(&given, "--first").map_err(local)?)
        .map_err(local)?;
    let (b, second) = units
        .component("--second", group(&given, "--second").map_err(local)?)
        .map_err(local)?;
    if a.trim() == b.trim() {
        return Err(wrong("identify the two feeds by distinct names"));
    }
    let [source] = group::<1>(&given, "--source").map_err(local)?;
    let source = label(source, "--source").map_err(local)?;
    let grams = |key: &str| {
        let [value] = group::<1>(&given, key).map_err(local)?;
        number(value, key).map_err(local)
    };
    let scale = Scale {
        batch_g: grams("--batch-g")?,
        step_g: grams("--step-g")?,
        error_g: grams("--error-g")?,
    };
    units.check(USAGE)?;
    let result = scale.recipes([first, second], &windows).map_err(|reason| {
        let mut error = Refused::from(reason);
        error.deciding = Some(MEASUREMENT.to_owned());
        error
    })?;
    let duties = windows.iter().map(duty).collect::<Vec<_>>().join(",");
    let bands = result.bands.iter().map(band).collect::<Vec<_>>().join(",");
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.melt-recipes.v1","inputs":{{"first":{},"second":{},"#,
            r#""batch_g":"{}","step_g":"{}","error_g":"{}","windows":[{}],"source":{}}},"#,
            r#""batch_steps":{},"bands":[{}],"limitations":{}}}"#,
        ),
        pure(a, first),
        pure(b, second),
        digits(scale.batch_g),
        digits(scale.step_g),
        digits(scale.error_g),
        duties,
        json::string(source),
        result.batch_steps,
        bands,
        json::strings(LIMITS),
    ))
}
