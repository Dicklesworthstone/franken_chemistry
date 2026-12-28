//! Molecular screens from phase functions, neighbours or dimer calculations.

pub(crate) mod fusion;
pub(crate) mod virial;

use fchem_elements::{Rational, Refusal};
use fchem_molgraph::read_smiles;
use fchem_rung_meso::melting_neighbour::{Chain, Estimate, Family, RULE, Record, Rule};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem screen melting STRUCTURE --reference STRUCTURE=KELVIN [--reference STRUCTURE=KELVIN ...] [--exploratory]";

/// The nearest hundredth, as a JSON number. Every value here is a temperature or an error, so none is negative.
fn hundredths(value: Rational) -> Result<String, Refusal> {
    let scaled = value
        .checked_mul(Rational::integer(100))?
        .checked_add(Rational::new(1, 2)?)?;
    let whole = scaled.numerator().div_euclid(scaled.denominator());
    Ok(format!("{}.{:02}", whole / 100, whole % 100))
}

/// A temperature typed with its unit, as `317K`, `44C` or `44 °C`: the number in kelvin to write instead, and why.
fn with_unit(text: &str) -> Option<(String, String)> {
    let (number, celsius) = match text.strip_suffix('K') {
        Some(number) => (number.trim_end(), false),
        None => (
            text.strip_suffix("°C")
                .or_else(|| text.strip_suffix('C'))?
                .trim_end(),
            true,
        ),
    };
    let value: Rational = number.parse().ok()?;
    if !celsius {
        let said = "Leave the unit out: the temperature is in kelvin.".to_owned();
        return Some((number.to_owned(), said));
    }
    let kelvin = value.checked_add(Rational::new(27_315, 100).ok()?).ok()?;
    if kelvin <= Rational::ZERO {
        return None;
    }
    let kelvin = hundredths(kelvin).ok()?;
    let said = format!("The temperature is in kelvin: {number} °C is {kelvin} K.");
    Some((kelvin, said))
}

fn exact(value: Rational) -> String {
    json::string(&value.to_string())
}

fn past(record: &Record, estimate: &Estimate, within: Rational) -> Result<String, Refusal> {
    let target = estimate.target;
    let missed = record
        .missed(target)
        .map_or_else(|| "null".to_owned(), |missed| missed.to_string());
    Ok(format!(
        "{{\"panel\":{},\"setup\":{},\"compared_with\":{},\"placed_like_these\":{},\"mean_abs_error_K\":{},\"worst_K\":{},\"within_K\":{},\"hits\":{},\"of\":{},\"scored_this_structure\":{},\"missed_this_structure\":{missed}}}",
        json::string(&record.name),
        json::string(&record.setup),
        json::string(&record.compared_with),
        record.placed_like(estimate),
        hundredths(record.mean_abs_error_k)?,
        hundredths(record.worst_k)?,
        hundredths(within)?,
        record.within,
        record.count,
        record.scored(target),
    ))
}

fn record(rule: &Rule, estimate: &Estimate, given: &[(Chain, Rational)]) -> Outcome {
    let target = estimate.target;
    let references: Vec<String> = estimate
        .references
        .iter()
        .map(|(chain, t)| {
            format!(
                "{{\"structure\":{},\"smiles\":{},\"tm_K\":{}}}",
                json::string(&chain.to_string()),
                json::string(&chain.smiles()),
                exact(*t)
            )
        })
        .collect();
    let unused: Vec<String> = given
        .iter()
        .filter(|g| !estimate.references.contains(g))
        .map(|(chain, _)| chain.to_string())
        .collect();
    let history: Vec<&Record> = rule.history(estimate).collect();
    // The rule has a record for every kind of estimate that it makes. An answer without one would hide that.
    let worst = history
        .iter()
        .map(|record| record.worst_k)
        .max()
        .ok_or_else(|| Refused::internal(format!("no recorded error covers {target}")))?;
    let past = history
        .iter()
        .map(|record| past(record, estimate, rule.within_k))
        .collect::<Result<Vec<_>, _>>()?;
    let exposure = rule.exposure(target).map_or_else(
        || "null".to_owned(),
        |seen| {
            format!(
                "{{\"molecule_id\":{},\"role\":{}}}",
                json::string(&seen.molecule_id),
                json::string(&seen.role)
            )
        },
    );
    let mut limitations = vec![
        "This is a model estimate, not a measurement. The past errors come from structures whose melting temperatures were already known when the rule was chosen. They do not bound the error here.",
        "Each past error is the score of a set of chains that includes this family and carbon parity, estimated from as many references. Where placed_like_these is false, the set has no chain of this family and parity whose references lay on this side with the nearer one at this distance. The scores are copied from the study, and records that share structures are not separate evidence.",
        "The reference temperatures must belong to comparable solids at ambient pressure. This program cannot check that.",
        "It says nothing about fusion heat, polymorphs, supercooling or a commercial lot.",
    ];
    if !history.iter().any(|record| record.placed_like(estimate)) {
        limitations.push("None of the listed comparisons scored a chain of this family and parity from references on this side with the nearer one at this distance. The past errors may be too low for this estimate.");
    }
    if rule.exposure(target).is_none() {
        limitations.push("The structure is not in the list of structures used by earlier studies. That does not show that its melting temperature was unknown to them.");
    }
    let stress = estimate.reference_stress_k;
    Ok(format!(
        "{{\"schema\":\"fchem.screen-melting.v1\",\"target\":{{\"structure\":{},\"smiles\":{}}},\"tm_K\":{},\"tm_K_exact\":{},\"if_references_are_off\":{{\"by_K\":{},\"lo_K\":{},\"hi_K\":{},\"exact_lo\":{},\"exact_hi\":{}}},\"method\":{},\"exploratory\":{},\"references\":[{}],\"references_not_used\":{},\"worst_past_error_K\":{},\"past_errors\":[{}],\"exposure\":{exposure},\"rule\":{{\"file\":{},\"blake3\":{}}},\"limitations\":{}}}",
        json::string(&target.to_string()),
        json::string(&target.smiles()),
        hundredths(estimate.tm_k)?,
        exact(estimate.tm_k),
        hundredths(rule.reference_error_k)?,
        hundredths(stress.lo())?,
        hundredths(stress.hi())?,
        exact(stress.lo()),
        exact(stress.hi()),
        json::string(estimate.method.as_str()),
        Rule::exploratory(target),
        references.join(","),
        json::strings(&unused),
        hundredths(worst)?,
        past.join(","),
        json::string(RULE.path),
        json::string(&format!("b3:{}", RULE.blake3)),
        json::strings(&limitations),
    ))
}

/// Read `acid:14` or any SMILES of the same molecule.
pub(crate) fn structure(text: &str) -> Result<Chain, Refused> {
    if text
        .split_once(':')
        .is_some_and(|(family, _)| Family::named(family).is_some())
    {
        return Ok(text.parse()?);
    }
    let molecule = read_smiles(text).map_err(|e| {
        Refused::typed(
            e.code.as_str(),
            format!("{text:?}: {}", e.reason),
            format!(
                "Write a family and carbon count, such as acid:14. For a SMILES: {}",
                e.next_actions.join(" ")
            ),
        )
    })?;
    Ok(Chain::of(&molecule)?)
}

/// Estimate one melting temperature. One or two references are used as given. From more, the rule picks two.
pub(crate) fn melting(args: &[String], _sources: &Sources) -> Outcome {
    let wrong = |what: String| Refused::usage(what, format!("Usage: {USAGE}"));
    let mut target = None;
    let mut given: Vec<(Chain, Rational)> = Vec::new();
    let mut exploratory = false;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--exploratory" => exploratory = true,
            "--reference" => {
                let text = rest
                    .next()
                    .ok_or_else(|| wrong("--reference needs STRUCTURE=KELVIN".to_owned()))?;
                // An acid's SMILES holds `=`, so the last one separates the temperature.
                let (name, kelvin) = text
                    .rsplit_once('=')
                    .ok_or_else(|| wrong(format!("--reference {text} is not STRUCTURE=KELVIN")))?;
                let kelvin = kelvin.parse().map_err(|_| {
                    let what =
                        format!("--reference {text}: {kelvin:?} is not a plain decimal number");
                    match with_unit(kelvin) {
                        Some((meant, said)) => Refused::usage(
                            what,
                            format!("{said} Write --reference {name}={meant}. Usage: {USAGE}"),
                        ),
                        None => wrong(what),
                    }
                })?;
                given.push((structure(name)?, kelvin));
            }
            flag if flag.starts_with("--") => return Err(wrong(format!("unknown option {flag}"))),
            name if target.is_none() => target = Some(structure(name)?),
            extra => return Err(wrong(format!("{extra:?} is a second structure"))),
        }
    }
    let target = target.ok_or_else(|| wrong("name the structure to estimate".to_owned()))?;
    // They are a set. The record must not follow the order of the command line.
    given.sort_unstable();
    let rule = Rule::frozen()?;
    let own = given.iter().any(|(chain, _)| *chain == target);
    let estimate = if given.len() > 2 && !own {
        rule.compare(target, &given, exploratory)?
    } else {
        rule.predict(target, &given, exploratory)?
    };
    record(rule, &estimate, &given)
}
