//! PROT-SORP-01. The film record remains readable without a transport model.

use crate::envelope::{Outcome, Refused};
use crate::json::{optional, string};
use crate::sources::{Sources, unread};
use fchem_elements::{Rational as Q, RationalInterval as Bounds, RefusalCode};
use fchem_rung_meso::cli::json::interval_json;
use fchem_rung_meso::migration::uptake::{
    Fit, FitError, MAX_READINGS, Reading, Step, Summary, Witness,
};
use fchem_rung_network::digits;
use std::collections::BTreeMap;

pub(crate) const USAGE: &str = "fchem polymer uptake FILE|- [--fit]";
const LAYOUT: &str = "Use the water-vapour-step v1 format in annex/fchem-cli/examples/inputs/humidity-step.mass. State time in s and corrected film mass in mg.";
const CHECK: &str = "Repeat the weighing on the same film. Check dry mass, other mass loss, geometry and blank, and bound the equilibrium mass independently.";
const MODEL: &str =
    "fixed-slab uniform-start constant-surface fick-mutual polymer mass-per-current-volume";
const COLUMNS: &str = "time_s mass_lo_mg mass_hi_mg";
const MILLION: Q = Q::integer(1_000_000);

pub(crate) fn request(args: &[String]) -> Result<(&str, bool), Refused> {
    match args {
        [path] if !path.starts_with("--") => Ok((path, false)),
        [path, fit] if !path.starts_with("--") && fit == "--fit" => Ok((path, true)),
        _ => Err(Refused::usage(
            "give one mass trace, optionally followed by --fit",
            format!("Usage: {USAGE}"),
        )),
    }
}

fn invalid(why: impl Into<String>) -> Refused {
    Refused::usage(why, LAYOUT)
}

fn missing(key: &str) -> Refused {
    Refused::typed(
        "FCHEM-ID-MISSING-AXIS",
        format!("missing {key} in the humidity step"),
        LAYOUT,
    )
}

fn number(text: &str, key: &str) -> Result<Q, Refused> {
    text.parse::<Q>().map_err(|e| {
        if e.code == RefusalCode::Overflow {
            super::arithmetic(e)
        } else {
            invalid(format!("expected a number for {key}, found {text:?}"))
        }
    })
}

fn temperature(text: &str) -> Result<Q, Refused> {
    let kelvin = text.strip_suffix('K');
    let celsius = text.strip_suffix("°C").or_else(|| text.strip_suffix('C'));
    let value = number(kelvin.or(celsius).unwrap_or(text), "temperature_k")?;
    // The fit uses a single isothermal trace. A unit slip here can mislabel
    // the entire result without changing a single residual.
    if celsius.is_some() || (kelvin.is_none() && value > Q::ZERO && value < Q::integer(200)) {
        let mut fix =
            "For °C add 273.15. For a genuine temperature below 200 K, append K, for example 25K."
                .to_owned();
        if let Ok(t) = value.checked_add(Q::new(27315, 100).map_err(super::arithmetic)?)
            && t > Q::ZERO
        {
            fix.push_str(&format!(" {} °C is {} K.", digits(value), digits(t)));
        }
        return Err(Refused::usage(
            "temperature_k requires unambiguous kelvin",
            fix,
        ));
    }
    Ok(value)
}

fn scaled(text: &str, key: &str) -> Result<Q, Refused> {
    number(text, key)?
        .checked_div(MILLION)
        .map_err(super::arithmetic)
}

fn bounds(lo: &str, hi: &str, key: &str) -> Result<Bounds, Refused> {
    Bounds::new(scaled(lo, key)?, scaled(hi, key)?)
        .map_err(|_| invalid(format!("reversed {key} range")))
}

fn pair<'a>(text: &'a str, key: &str) -> Result<(&'a str, &'a str), Refused> {
    let mut words = text.split_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some(a), Some(b), None) => Ok((a, b)),
        _ => Err(invalid(format!("expected two numbers for {key}"))),
    }
}

struct Record<'a> {
    specimen: &'a str,
    source: &'a str,
    origin: &'a str,
    step: Step,
    equilibrium: Option<(Bounds, &'a str)>,
    model: bool,
}

fn parse(text: &str) -> Result<Record<'_>, Refused> {
    if text.len() > 65536 {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            "the mass trace exceeds 64 KiB",
            "Use one complete record of up to 64 readings.",
        ));
    }
    // Check the original byte budget first. Only final whitespace is
    // harmless. A gap within the record could hide a missing observation.
    let mut lines = text.trim_end().lines().map(str::trim);
    if let Some(row) = lines.clone().position(str::is_empty) {
        return Err(invalid(format!(
            "empty line {} inside the humidity step",
            row + 1
        )));
    }
    if lines.next() != Some("water-vapour-step v1") {
        return Err(invalid("expected water-vapour-step v1 on line 1"));
    }
    let mut fields = BTreeMap::new();
    loop {
        let line = lines.next().ok_or_else(|| missing(COLUMNS))?;
        if line == COLUMNS {
            break;
        }
        if line.split_whitespace().next() == Some("time_s") {
            return Err(invalid(format!("expected {COLUMNS}")));
        }
        let (key, value) = line
            .split_once(char::is_whitespace)
            .ok_or_else(|| invalid(format!("expected a key and value before {COLUMNS}")))?;
        let value = value.trim();
        if value.is_empty() || value.len() > 1024 || value.chars().any(char::is_control) {
            return Err(invalid(format!(
                "expected 1 to 1024 bytes without control characters in {key}"
            )));
        }
        if fields.insert(key, value).is_some() {
            return Err(invalid(format!("repeated field {key}")));
        }
    }
    let mut take = |key: &str| fields.remove(key).ok_or_else(|| missing(key));
    let origin = take("origin")?;
    if !matches!(origin, "synthetic" | "user-supplied") {
        return Err(invalid("origin must be synthetic or user-supplied"));
    }
    let specimen = take("specimen")?;
    let source = take("source")?;
    let temperature_k = temperature(take("temperature_k")?)?;
    let (from, to) = pair(take("humidity_fraction")?, "humidity_fraction")?;
    let (lo, hi) = pair(take("thickness_um")?, "thickness_um")?;
    let exposed_faces = take("exposed_faces")?
        .parse::<u8>()
        .map_err(|_| invalid("expected 1 or 2 exposed faces"))?;
    let late_start_s = number(take("late_start_s")?, "late_start_s")?;
    let max_abs_rate_kg_s = scaled(take("max_abs_rate_mg_s")?, "max_abs_rate_mg_s")?;
    let equilibrium = match (
        fields.remove("equilibrium_mg"),
        fields.remove("equilibrium_source"),
    ) {
        (Some(m), Some(basis)) => {
            let (a, b) = pair(m, "equilibrium_mg")?;
            let range = bounds(a, b, "equilibrium_mg")?;
            if range.lo() <= Q::ZERO {
                return Err(invalid("equilibrium_mg must be positive"));
            }
            Some((range, basis))
        }
        (None, None) => None,
        (Some(_), None) => return Err(missing("equilibrium_source")),
        (None, Some(_)) => return Err(missing("equilibrium_mg")),
    };
    let model = match fields.remove("model") {
        Some(MODEL) => true,
        None => false,
        Some(_) => {
            return Err(Refused::typed(
                "FCHEM-RUNG-DIFFUSION-KIND",
                "this fit supports only a constant Fick mutual diffusivity in a fixed film",
                format!(
                    "Omit model and --fit to inspect the readings. For a fit the declaration is model {MODEL}"
                ),
            ));
        }
    };
    if let Some(key) = fields.keys().next() {
        return Err(invalid(format!("unknown humidity step field {key:?}")));
    }
    let mut readings = Vec::new();
    for (index, line) in lines.enumerate() {
        if index >= MAX_READINGS {
            return Err(Refused::resource(
                "FCHEM-WK-BUDGET",
                "more than 64 mass readings",
                "Use one complete step with at most 64 readings.",
            ));
        }
        let mut words = line.split_whitespace();
        let (Some(time), Some(lower), Some(upper), None) =
            (words.next(), words.next(), words.next(), words.next())
        else {
            return Err(invalid(format!(
                "reading {} must give time and two mass bounds",
                index + 1
            )));
        };
        readings.push(Reading {
            time_s: number(time, "time_s")?,
            mass_kg: bounds(lower, upper, "mass_mg")?,
        });
    }
    Ok(Record {
        specimen,
        source,
        origin,
        equilibrium,
        model,
        step: Step {
            temperature_k,
            initial_rh: number(from, "initial RH")?,
            final_rh: number(to, "final RH")?,
            thickness_m: bounds(lo, hi, "thickness_um")?,
            exposed_faces,
            late_start_s,
            max_abs_rate_kg_s,
            readings,
        },
    })
}

fn micro(value: Q) -> Result<String, Refused> {
    value
        .checked_mul(MILLION)
        .map(fchem_rung_network::digits)
        .map_err(super::arithmetic)
}

fn range(bounds: Bounds) -> Result<String, Refused> {
    Ok(format!(
        r#"{{"lo":"{}","hi":"{}"}}"#,
        micro(bounds.lo())?,
        micro(bounds.hi())?
    ))
}

fn witness(w: Witness) -> String {
    format!(
        r#"{{"rate_per_s":"{}","initial_kg":"{}","equilibrium_kg":"{}"}}"#,
        w.rate_per_s, w.initial_kg, w.equilibrium_kg
    )
}

fn fitted(fit: Fit) -> String {
    format!(
        r#"{{"rate_per_s":{},"apparent_mutual_m2_s":{},"slow":{},"fast":{},"cells":{},"scope":"Apparent Fick mutual diffusivity over the entire step, polymer frame, mass per current volume. Outer bounds can include gaps. No self diffusivity, isotherm, swelling or chemical inference."}}"#,
        interval_json(fit.rate_per_s, "1/s"),
        interval_json(fit.apparent_mutual_m2_s, "m^2/s"),
        witness(fit.slow),
        witness(fit.fast),
        fit.cells
    )
}

impl Record<'_> {
    fn payload(&self, summary: Summary, fit: Option<Fit>) -> Outcome {
        let step = &self.step;
        let grid = step
            .readings
            .iter()
            .map(|row| {
                Ok(format!(
                    r#"{{"time_s":"{}","mass_mg":{}}}"#,
                    digits(row.time_s),
                    range(row.mass_kg)?
                ))
            })
            .collect::<Result<Vec<_>, Refused>>()?
            .join(",");
        let end = match self.equilibrium {
            Some((mass, source)) => format!(
                r#"{{"mass_mg":{},"source":{}}}"#,
                range(mass)?,
                string(source)
            ),
            None => "null".to_owned(),
        };
        let reading = if summary.meets_rate_limit {
            "Every late interval meets the stated rate limit. This alone cannot establish the final mass."
        } else {
            "At least one late interval could exceed the stated rate limit. Continue weighing the film."
        };
        Ok(format!(
            concat!(
                r#"{{"schema":"fchem.polymer-uptake.v1","origin":{},"specimen":{},"source":{},"temperature_k":"{}","#,
                r#""initial_rh":"{}","final_rh":"{}","thickness_um":{},"exposed_faces":{},"readings":[{}],"change_mg":{},"#,
                r#""late_start_s":"{}","late_intervals":{},"max_abs_rate_mg_s":"{}","worst_abs_rate_mg_s":"{}","#,
                r#""meets_rate_limit":{},"reading":{},"equilibrium":{},"model":{},"fit":{},"#,
                r#""limits":"The masses refer to the corrected film. A change in mass alone does not identify water. Neither material identity nor the measurement errors have been independently checked."}}"#
            ),
            string(self.origin),
            string(self.specimen),
            string(self.source),
            digits(step.temperature_k),
            digits(step.initial_rh),
            digits(step.final_rh),
            range(step.thickness_m)?,
            step.exposed_faces,
            grid,
            range(summary.change_kg)?,
            digits(step.late_start_s),
            summary.late_intervals,
            micro(step.max_abs_rate_kg_s)?,
            micro(summary.worst_abs_rate_kg_s)?,
            summary.meets_rate_limit,
            string(reading),
            end,
            optional(self.model.then_some(MODEL)),
            fit.map_or_else(|| "null".to_owned(), fitted)
        ))
    }

    fn fit(&self) -> Result<Fit, Refused> {
        let (end, _) = self
            .equilibrium
            .ok_or_else(|| missing("equilibrium_mg and equilibrium_source"))?;
        if !self.model {
            return Err(missing("model"));
        }
        self.step.fit_constant_fick(end).map_err(|error| match error {
            FitError::NotEquilibrated(_) => Refused::typed(
                "FCHEM-PROT-NOT-EQUILIBRATED",
                "the declared late mass rate criterion does not hold for the full reading ranges",
                "Extend the hold. Allow enough time between readings to resolve the rate including measurement uncertainty.",
            ),
            FitError::Refused(r) => super::arithmetic(r),
        })
    }
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let (path, fit) = request(args)?;
    let text = sources.text(path).map_err(|e| unread(path, &e, LAYOUT))?;
    let record = parse(text)?;
    let summary = record.step.summarize().map_err(super::arithmetic)?;
    if !fit {
        return record.payload(summary, None);
    }
    match record.fit() {
        Ok(answer) => record.payload(summary, Some(answer)),
        Err(mut refusal) => {
            refusal.payload = Some(record.payload(summary, None)?);
            refusal.deciding = Some(CHECK.to_owned());
            refusal.protocols.push("PROT-SORP-01".to_owned());
            Err(refusal)
        }
    }
}
