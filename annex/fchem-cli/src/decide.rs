//! `fchem decide touch`: contact heat against a reference foam, and overnight recharge (FW-77.02).
//!
//! The comparison is `fchem_rung_meso::decide_touch`. This module reads the arguments and writes the record.

use std::collections::BTreeMap;

use fchem_elements::Rational;
use fchem_rung_meso::decide_touch::{
    Decision, Dwell, Foam, GRID, Limit, Reach, SCENARIO, SOLVER, Study, Unknown, WRITER,
};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const CONTACT_USAGE: &str = "fchem decide touch contact MELTING_C FUSION_J_G --errors K J_G [--reference-errors K J_G] [--seconds 60|1800|28800]";
pub(crate) const RECHARGE_USAGE: &str = "fchem decide touch recharge MELTING_C FUSION_J_G --errors K J_G --supercooling K --supercooling-error K [--threshold 0.8|0.9|0.95]";

const PLACES: u32 = 6;
const ERRORS: (&str, &str) = (
    "--errors",
    "the errors of the melting point and the fusion heat",
);
const COMFORT: &str = "Heat taken up is not a comfort or coolness rating.";

/// A JSON number with six decimals. `numerator` is in millionths.
fn millionths(numerator: i128) -> String {
    let (sign, size) = (
        if numerator < 0 { "-" } else { "" },
        numerator.unsigned_abs(),
    );
    let unit = 10_u128.pow(PLACES);
    format!("{sign}{}.{:06}", size / unit, size % unit)
}

/// The value in millionths, rounded down, and whether that lost anything.
fn floor(value: Rational) -> Result<(i128, bool), Refused> {
    let scaled = value.checked_mul(Rational::integer(10_i128.pow(PLACES)))?;
    let whole = scaled.numerator().div_euclid(scaled.denominator());
    Ok((whole, Rational::integer(whole) != scaled))
}

pub(crate) fn down(value: Rational) -> Result<String, Refused> {
    Ok(millionths(floor(value)?.0))
}

pub(crate) fn up(value: Rational) -> Result<String, Refused> {
    let (whole, more) = floor(value)?;
    Ok(millionths(whole + i128::from(more)))
}

/// Toward zero, so a printed distance never passes the boundary.
fn thousandths(value: Rational) -> Result<String, Refused> {
    let whole = floor(value)?.0 / 1000;
    Ok(format!("{}.{:03}", whole / 1000, whole % 1000))
}

pub(crate) fn exact(value: Rational) -> String {
    json::string(&value.to_string())
}

fn reach(reach: Reach) -> Result<String, Refused> {
    Ok(format!(
        "{{\"distance\":{},\"at\":{}}}",
        thousandths(reach.distance)?,
        json::string(reach.stop.as_str())
    ))
}

fn limit(limit: &Limit) -> Result<String, Refused> {
    Ok(format!(
        "{}:{{\"down\":{},\"up\":{}}}",
        json::string(limit.input.as_str()),
        reach(limit.down)?,
        reach(limit.up)?
    ))
}

fn unknown(unknown: &Unknown) -> Result<String, Refused> {
    Ok(format!(
        "{{\"input\":{},\"error\":{},\"matters\":{},\"settles_at\":{},\"open_at\":{}}}",
        json::string(unknown.input.as_str()),
        up(unknown.error)?,
        unknown.matters,
        unknown
            .settles_at
            .map_or_else(|| Ok("null".to_owned()), down)?,
        up(unknown.open_at)?,
    ))
}

/// The arguments of one question: two numbers, then flags that each appear once.
struct Asked<'a> {
    usage: &'static str,
    positions: Vec<Rational>,
    flags: BTreeMap<&'a str, Vec<&'a str>>,
}

impl<'a> Asked<'a> {
    fn read(
        args: &'a [String],
        known: &[(&str, usize)],
        usage: &'static str,
    ) -> Result<Self, Refused> {
        let mut asked = Self {
            usage,
            positions: Vec::new(),
            flags: BTreeMap::new(),
        };
        let mut rest = args.iter().map(String::as_str);
        while let Some(arg) = rest.next() {
            if let Some((_, count)) = known.iter().find(|(flag, _)| *flag == arg) {
                let values: Vec<&str> = rest.by_ref().take(*count).collect();
                if values.len() != *count {
                    return Err(asked.wrong(format!("{arg} needs {count} value(s)")));
                }
                if asked.flags.insert(arg, values).is_some() {
                    return Err(asked.wrong(format!("{arg} is given twice")));
                }
            } else if arg.starts_with("--") {
                return Err(asked.wrong(format!("unknown option {arg}")));
            } else {
                let value = asked.number(arg)?;
                asked.positions.push(value);
            }
        }
        Ok(asked)
    }

    fn wrong(&self, what: String) -> Refused {
        Refused::usage(what, format!("Usage: {}", self.usage))
    }

    fn number(&self, text: &str) -> Result<Rational, Refused> {
        text.parse()
            .map_err(|_| self.wrong(format!("{text:?} is not a plain decimal number")))
    }

    /// Refuse a question that lacks a value which only a measurement gives. A zero would say that the value is exact, and the
    /// verdict would look firmer than the data are.
    fn needs(&self, values: &[(&str, &str)]) -> Result<(), Refused> {
        let absent = |(flag, _): &&(&str, &str)| !self.flags.contains_key(flag);
        let missing: Vec<&(&str, &str)> = values.iter().filter(absent).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let list = |part: fn(&(&str, &str)) -> String| {
            let parts: Vec<String> = missing.iter().map(|value| part(value)).collect();
            parts.join(", ")
        };
        let cold = missing.iter().any(|(flag, _)| *flag == "--supercooling");
        let code = if cold {
            "FCHEM-PROT-SUPERCOOL-UNMODELLED"
        } else {
            "FCHEM-CLM-UNSTATED-UNCERTAINTY"
        };
        let mut refused = Refused::typed(
            code,
            format!("not given: {}", list(|(_, what)| (*what).to_owned())),
            format!(
                "Add {}. A 0 asks what would hold if a value were exact. Usage: {}",
                list(|(flag, _)| format!("`{flag}`")),
                self.usage
            ),
        );
        refused.deciding = Some(
            "Melting and freezing of the same lot by DSC, each value with its uncertainty."
                .to_owned(),
        );
        refused.protocols = ["PROT-DSC-02", "PROT-DSC-60"]
            .iter()
            .take(if self.usage == RECHARGE_USAGE { 2 } else { 1 })
            .map(|name| (*name).to_owned())
            .collect();
        Err(refused)
    }

    /// The numbers after a flag. A flag that is absent gives zeros, so a question that must have it calls `needs` first.
    fn numbers<const N: usize>(&self, flag: &str) -> Result<[Rational; N], Refused> {
        let mut out = [Rational::ZERO; N];
        for (slot, text) in out
            .iter_mut()
            .zip(self.flags.get(flag).into_iter().flatten())
        {
            *slot = self.number(text)?;
        }
        Ok(out)
    }

    fn word(&self, flag: &str, default: &'a str) -> &'a str {
        self.flags
            .get(flag)
            .and_then(|values| values.first())
            .copied()
            .unwrap_or(default)
    }

    fn foam(&self) -> Result<Foam, Refused> {
        let [melting_c, fusion_j_g] = *self.positions.as_slice() else {
            return Err(
                self.wrong("give a melting point in °C and a fusion heat in J/g".to_owned())
            );
        };
        let [melting_error_k, fusion_error_j_g] = self.numbers("--errors")?;
        Ok(Foam {
            melting_c,
            fusion_j_g,
            melting_error_k,
            fusion_error_j_g,
        })
    }
}

/// What distinguishes the two questions in a record.
struct Question<'a> {
    name: &'a str,
    requirement: String,
    units: &'a str,
    /// Members of the `inputs` object, with their JSON values.
    inputs: Vec<(&'a str, String)>,
    limitations: Vec<&'a str>,
}

fn record(question: &Question<'_>, foam: &Foam, decision: &Decision) -> Outcome {
    let inputs: Vec<String> = [
        ("melting_C", exact(foam.melting_c)),
        ("fusion_J_g", exact(foam.fusion_j_g)),
        ("melting_error_K", exact(foam.melting_error_k)),
        ("fusion_error_J_g", exact(foam.fusion_error_j_g)),
    ]
    .iter()
    .chain(&question.inputs)
    .map(|(key, value)| format!("{}:{value}", json::string(key)))
    .collect();
    let limits = decision
        .limits
        .iter()
        .map(limit)
        .collect::<Result<Vec<_>, _>>()?;
    let unknowns = decision
        .unknowns
        .iter()
        .map(unknown)
        .collect::<Result<Vec<_>, _>>()?;
    let mut limitations = vec![
        "The heat and recharge values are a table. A Python slab model computed it for one assumed scenario; no Rust kernel did. The assumptions are in the scenario file.",
        "The range includes difference.allowance, the largest error found when the table was checked against the same model on a finer grid. It was measured at those points and is not a bound.",
        "The error of the model itself is unknown and not included. The verdict holds for this model and these error ranges only.",
        "Each settles_at assumes that the center values stay as given. A new measurement with another center value is a new question.",
        "Each distance_to_change moves one input with every other at its center value, without the allowance. Errors that act together can change the answer sooner.",
    ];
    limitations.extend(&question.limitations);
    Ok(format!(
        "{{\"schema\":\"fchem.decide-touch.v1\",\"question\":{},\"requirement\":{},\"verdict\":{},\"at_center\":{},\"difference\":{{\"units\":{},\"center\":{},\"allowance\":{},\"lo\":{},\"hi\":{},\"exact_center\":{},\"exact_lo\":{},\"exact_hi\":{}}},\"flipping\":[{}],\"distance_to_change\":{{{}}},\"inputs\":{{{}}},\"source\":{{\"grid\":{},\"grid_blake3\":{},\"scenario\":{},\"scenario_blake3\":{},\"computed_by\":{},\"model\":{}}},\"limitations\":{}}}",
        json::string(question.name),
        json::string(&question.requirement),
        json::string(decision.verdict.as_str()),
        json::string(decision.standing.as_str()),
        json::string(question.units),
        down(decision.difference)?,
        up(decision.allowance)?,
        down(decision.range.lo())?,
        up(decision.range.hi())?,
        exact(decision.difference),
        exact(decision.range.lo()),
        exact(decision.range.hi()),
        unknowns.join(","),
        limits.join(","),
        inputs.join(","),
        json::string(GRID.path),
        json::string(&format!("b3:{}", GRID.blake3)),
        json::string(SCENARIO.path),
        json::string(&format!("b3:{}", SCENARIO.blake3)),
        json::string(WRITER),
        json::string(SOLVER),
        json::strings(&limitations),
    ))
}

/// Does the rival foam take up more heat than the study's reference foam?
pub(crate) fn contact(args: &[String], _sources: &Sources) -> Outcome {
    let known = [("--errors", 2), ("--reference-errors", 2), ("--seconds", 1)];
    let asked = Asked::read(args, &known, CONTACT_USAGE)?;
    let rival = asked.foam()?;
    asked.needs(&[ERRORS])?;
    let study = Study::published()?;
    let [melting_error_k, fusion_error_j_g] = asked.numbers("--reference-errors")?;
    let reference = Foam {
        melting_error_k,
        fusion_error_j_g,
        ..study.reference
    };
    let dwell: Dwell = asked.word("--seconds", "1800").parse()?;
    let decision = study.contact(&rival, &reference, dwell)?;
    let question = Question {
        name: "contact",
        requirement: format!(
            "In {} s of contact the rival foam takes up more heat than the reference foam.",
            dwell.seconds()
        ),
        units: "rival minus reference, kJ/m2",
        inputs: vec![
            ("seconds", dwell.seconds().to_owned()),
            ("reference_melting_C", exact(reference.melting_c)),
            ("reference_fusion_J_g", exact(reference.fusion_j_g)),
            ("reference_melting_error_K", exact(melting_error_k)),
            ("reference_fusion_error_J_g", exact(fusion_error_j_g)),
        ],
        limitations: if asked.flags.contains_key("--reference-errors") {
            vec![COMFORT]
        } else {
            vec![
                "The reference is the foam that the study declares, so its values count as exact. For a real reference foam give --reference-errors.",
                COMFORT,
            ]
        },
    };
    record(&question, &rival, &decision)
}

/// Does the foam give back more than the target share of its fusion heat overnight?
pub(crate) fn recharge(args: &[String], _sources: &Sources) -> Outcome {
    let known = [
        ("--errors", 2),
        ("--supercooling", 1),
        ("--supercooling-error", 1),
        ("--threshold", 1),
    ];
    let asked = Asked::read(args, &known, RECHARGE_USAGE)?;
    let foam = asked.foam()?;
    asked.needs(&[
        ERRORS,
        (
            "--supercooling",
            "how far below its melting point the foam freezes",
        ),
        ("--supercooling-error", "the error of that supercooling"),
    ])?;
    let [supercooling] = asked.numbers("--supercooling")?;
    let [error] = asked.numbers("--supercooling-error")?;
    let target = asked.number(asked.word("--threshold", "0.9"))?;
    let decision = Study::published()?.recharge(&foam, (supercooling, error), target)?;
    let question = Question {
        name: "recharge",
        requirement: format!(
            "In 28800 s at rest the foam gives back more than {} of its fusion heat.",
            asked.word("--threshold", "0.9")
        ),
        units: "recharged fraction minus target",
        inputs: vec![
            ("supercooling_K", exact(supercooling)),
            ("supercooling_error_K", exact(error)),
            ("target_fraction", exact(target)),
        ],
        limitations: vec![
            "The target is the caller's choice. No owner threshold is set (OPEN-OWN-11).",
        ],
    };
    record(&question, &foam, &decision)
}
