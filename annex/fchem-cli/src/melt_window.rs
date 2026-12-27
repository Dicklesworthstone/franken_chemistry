//! Compare mixed and separate core materials on the same mass basis.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, enclosure::Interval};
use fchem_rung_meso::cli::json::interval_json;
use fchem_rung_meso::melt_window::{Comparison, Component, Extrema, Site, State, Window, Witness};
use fchem_rung_network::digits;

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem meso melt-window --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G --first-share LOW HIGH --kelvin COLD HOT --source TEXT";

pub(crate) const FLAGS: &[(&str, usize)] = &[
    ("--first", 4),
    ("--second", 4),
    ("--first-share", 2),
    ("--kelvin", 2),
    ("--source", 1),
];

const LIMITATIONS: &[&str] = &[
    "Gain is mixed minus separate in J/g of the two feeds at the same recipe. Heat already taken up by the cold endpoint is unavailable.",
    "One ideal liquid, pure crystals, constant heats of fusion and fixed pressure. Liquid amounts are mass fractions of the whole charge.",
    "The sweep covers the stated mass fractions. Bounds include numerical rounding. Pure properties are held fixed and model error is unknown.",
    "No sensible heat, shell, kinetics, cooling or recharge. Compare matched heating scans and phase fractions before choosing a construction.",
];

pub(crate) const MEASUREMENT: &str = "Measure the endpoint phase fractions and compare integrated heating scans (PROT-DSC-02) for matched masses, compositions and conditioning in both arrangements.";

fn wrong(why: impl Into<String>) -> Refused {
    Refused::usage(why, format!("Usage: {USAGE}"))
}

fn number(word: &str, field: &str) -> Result<Rational, Refused> {
    word.parse::<Rational>().map_err(|error| {
        if error.code.as_str() == "FCHEM-NUM-OVERFLOW" {
            Refused::typed(
                error.code.as_str(),
                format!("{field} exceeds the exact number range"),
                "Use fewer digits.",
            )
        } else {
            wrong(format!(
                "{field} needs an integer, decimal or fraction, got {word:?}"
            ))
        }
    })
}

pub(crate) fn label<'a>(text: &'a str, field: &str) -> Result<&'a str, Refused> {
    if text.trim().is_empty() || text.len() > 512 || text.chars().any(char::is_control) {
        return Err(wrong(format!(
            "{field} needs a nonblank single line of at most 512 bytes"
        )));
    }
    Ok(text)
}

fn group<'a, const N: usize>(
    given: &BTreeMap<&str, &'a [String]>,
    flag: &str,
) -> Result<&'a [String; N], Refused> {
    given
        .get(flag)
        .copied()
        .ok_or_else(|| wrong(format!("missing {flag}")))?
        .try_into()
        .map_err(|_| Refused::internal(format!("inconsistent option width for {flag}")))
}

pub(crate) fn component<T: AsRef<str>>(fields: &[T; 4]) -> Result<(&str, Component), Refused> {
    let [name, mass, melt, heat] = fields.each_ref().map(AsRef::as_ref);
    Ok((
        label(name, "component name")?,
        Component {
            molar_mass_g_mol: number(mass, "molar mass in g/mol")?,
            melting_k: number(melt, "pure melting point in K")?,
            fusion_j_g: number(heat, "heat of fusion in J/g")?,
        },
    ))
}

struct Inputs<'a> {
    window: Window,
    names: [&'a str; 2],
    source: &'a str,
}

fn read(mut args: &[String]) -> Result<Inputs<'_>, Refused> {
    let mut given = BTreeMap::new();
    while let Some((key, rest)) = args.split_first() {
        let Some(&(_, count)) = FLAGS.iter().find(|(flag, _)| *flag == key.as_str()) else {
            return Err(wrong(format!("unknown option {key}")));
        };
        let Some((values, tail)) = rest
            .split_at_checked(count)
            .filter(|(words, _)| !words.iter().any(|word| word.starts_with("--")))
        else {
            let unit = if count == 1 { "value" } else { "values" };
            return Err(wrong(format!("{key} needs {count} {unit}")));
        };
        if given.insert(key.as_str(), values).is_some() {
            return Err(wrong(format!("{key} is given twice")));
        }
        args = tail;
    }
    let (a, first) = component(group(&given, "--first")?)?;
    let (b, second) = component(group(&given, "--second")?)?;
    if a.trim() == b.trim() {
        return Err(wrong("identify the two components by distinct names"));
    }
    let [low, high] = group::<2>(&given, "--first-share")?;
    let lo = number(low, "lower mass fraction")?;
    let hi = number(high, "upper mass fraction")?;
    let first_share =
        RationalInterval::new(lo, hi).map_err(|_| wrong("give --first-share from low to high"))?;
    let [cold, hot] = group::<2>(&given, "--kelvin")?;
    let [source] = group::<1>(&given, "--source")?;
    Ok(Inputs {
        window: Window {
            first,
            second,
            first_share,
            cold_k: number(cold, "cold K")?,
            hot_k: number(hot, "hot K")?,
        },
        names: [a, b],
        source: label(source, "--source")?,
    })
}

pub(crate) fn pure(name: &str, p: Component) -> String {
    format!(
        r#"{{"name":{},"g_mol":"{}","melting_k":"{}","fusion_j_g":"{}"}}"#,
        json::string(name),
        digits(p.molar_mass_g_mol),
        digits(p.melting_k),
        digits(p.fusion_j_g)
    )
}

impl Inputs<'_> {
    fn json(&self) -> String {
        let w = self.window;
        format!(
            r#"{{"first":{},"second":{},"first_share":{{"lo":"{}","hi":"{}"}},"cold_k":"{}","hot_k":"{}","source":{}}}"#,
            pure(self.names[0], w.first),
            pure(self.names[1], w.second),
            digits(w.first_share.lo()),
            digits(w.first_share.hi()),
            digits(w.cold_k),
            digits(w.hot_k),
            json::string(self.source)
        )
    }
}

fn heat(x: Interval) -> String {
    interval_json(x, "J/g")
}

fn fraction(x: Interval) -> String {
    interval_json(x, "1")
}

fn extrema(e: Extrema) -> String {
    format!(r#"{{"min":{},"max":{}}}"#, heat(e.min), heat(e.max))
}

fn state(x: State) -> String {
    format!(
        r#"{{"liquid":{},"first_liquid":{},"second_liquid":{},"separate_liquid":{}}}"#,
        fraction(x.liquid),
        fraction(x.first_liquid),
        fraction(x.second_liquid),
        fraction(x.separate_liquid)
    )
}

fn witness(w: &Witness) -> String {
    let site = match w.site {
        Site::Low => "low",
        Site::High => "high",
        Site::ColdFirst => "cold-first",
        Site::ColdSecond => "cold-second",
        Site::HotFirst => "hot-first",
        Site::HotSecond => "hot-second",
    };
    format!(
        r#"{{"at":"{site}","first_share":{},"cold":{},"hot":{},"pooled_j_g":{},"separate_j_g":{},"gain_j_g":{}}}"#,
        fraction(w.first_share),
        state(w.cold),
        state(w.hot),
        heat(w.pooled_j_g),
        heat(w.separate_j_g),
        heat(w.gain_j_g)
    )
}

pub(crate) fn compare(args: &[String], _sources: &Sources) -> Outcome {
    let inputs = read(args)?;
    let answer = inputs.window.compare().map_err(|reason| {
        let mut refusal = Refused::from(reason);
        refusal.deciding = Some(MEASUREMENT.to_owned());
        refusal
    })?;
    let comparison = match answer.comparison {
        Comparison::PooledHigher => "pooled-higher",
        Comparison::SeparateHigher => "separate-higher",
        Comparison::BothSigns => "both-signs",
        Comparison::Equal => "equal",
        Comparison::PooledOrEqual => "pooled-or-equal",
        Comparison::SeparateOrEqual => "separate-or-equal",
        Comparison::Unresolved => "unresolved",
    };
    let rows = answer
        .witnesses
        .iter()
        .map(witness)
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        r#"{{"schema":"fchem.melt-window.v1","comparison":"{comparison}","gain_j_g":{},"pooled_j_g":{},"separate_j_g":{},"inputs":{},"witnesses":[{rows}],"limitations":{}}}"#,
        extrema(answer.gain_j_g),
        extrema(answer.pooled_j_g),
        extrema(answer.separate_j_g),
        inputs.json(),
        json::strings(LIMITATIONS)
    ))
}
