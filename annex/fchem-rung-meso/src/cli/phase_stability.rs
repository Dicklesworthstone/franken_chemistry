//! Will this mixture stay one phase? Prints one JSON record for a binary or ternary Flory-Huggins feed.
//!
//! ```text
//! phase_stability --segments 1000 1 4 --chi 0.3 0.3 0.9 --feed 0.4 0.2 0.4 --source "illustrative values"
//! ```
//!
//! `--chi` lists the pairs 1-2, 1-3, 2-3. A segment count or chi may be a range, `0.3..0.5`; the verdict then holds for
//! every value in it. Exit 0 is a proved verdict in the declared model, exit 2 a typed refusal.
//!
//! A feed of two components that splits also gets its two phases, between proved bounds. The trial composition only
//! proves the split; it is not a phase that forms.

use fchem_elements::enclosure::Interval;
use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_rung_meso::migration::coexistence::{BinaryPhase, coexisting_phases};
use fchem_rung_meso::migration::phase_tpd::{
    LocalCurvature, MAX_BOXES, PhaseStabilityVerdict, phase_stability,
};
use std::process::ExitCode;

const SCHEMA: &str = "fchem.phase-stability.v2";
const USAGE: &str = "phase_stability --segments N1 N2 [N3] --chi CHI12 [CHI13 CHI23] --feed PHI1 PHI2 [PHI3] \
                     --source TEXT [--max-boxes COUNT]";

/// Printed for a split of three components.
const NOT_CALCULATED: &str = "The phases are calculated for two components only. The trial composition proves the split; \
                              it is not a phase that forms.";

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (record, code) = execute(&arguments);
    println!("{record}");
    ExitCode::from(code)
}

/// The JSON record and exit code for one command line.
pub fn execute(arguments: &[String]) -> (String, u8) {
    match evaluate(arguments) {
        Ok(record) => (record, 0),
        Err(e) => {
            let actions: Vec<String> = e.next_actions.iter().map(|a| quote(a)).collect();
            let record = format!(
                "{{\"schema\":\"{SCHEMA}\",\"refusal\":\"{}\",\"reason\":{},\"next_actions\":[{}]}}",
                e.code,
                quote(&e.reason),
                actions.join(",")
            );
            (record, 2)
        }
    }
}

fn usage(reason: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, USAGE)
}

/// The values after `flag`, up to the next flag.
fn values<'a>(arguments: &'a [String], flag: &str) -> Result<&'a [String]> {
    let mut found = arguments.iter().enumerate().filter(|(_, a)| *a == flag);
    let (at, _) = found
        .next()
        .ok_or_else(|| usage(format!("{flag} is missing")))?;
    if found.next().is_some() {
        return Err(usage(format!("{flag} is given twice")));
    }
    let rest = &arguments[at + 1..];
    let end = rest
        .iter()
        .position(|a| a.starts_with("--"))
        .unwrap_or(rest.len());
    Ok(&rest[..end])
}

fn range(text: &str) -> Result<RationalInterval> {
    match text.split_once("..") {
        Some((lo, hi)) => RationalInterval::new(lo.parse()?, hi.parse()?),
        None => Ok(RationalInterval::point(text.parse()?)),
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    const FLAGS: [&str; 5] = ["--segments", "--chi", "--feed", "--source", "--max-boxes"];
    // Every other word belongs to the option before it, so only the first word can belong to none.
    let stray = arguments.first().filter(|a| !a.starts_with("--"));
    let unknown = |a: &&String| a.starts_with("--") && !FLAGS.contains(&a.as_str());
    if let Some(unknown) = stray.or_else(|| arguments.iter().find(unknown)) {
        return Err(usage(format!("{unknown} is not an option")));
    }
    let ranges = |flag| -> Result<Vec<RationalInterval>> {
        values(arguments, flag)?.iter().map(|x| range(x)).collect()
    };
    let model = FloryHuggins::new(&ranges("--segments")?, &ranges("--chi")?)?;
    let fractions: Result<Vec<Rational>> = values(arguments, "--feed")?
        .iter()
        .map(|x| x.parse())
        .collect();
    let feed = Composition::new(fractions?)?;
    let source = values(arguments, "--source")?.join(" ");
    if source.trim().is_empty() {
        return Err(usage(
            "state where the segment counts and interactions come from",
        ));
    }
    let boxes = if arguments.iter().any(|a| a == "--max-boxes") {
        let [count] = values(arguments, "--max-boxes")? else {
            return Err(usage("--max-boxes takes one count"));
        };
        count
            .parse()
            .map_err(|_| usage("--max-boxes takes a whole number"))?
    } else {
        MAX_BOXES
    };

    let result = phase_stability(&model, &feed, boxes)?;
    let verdict = match result.verdict() {
        PhaseStabilityVerdict::CertifiedGloballyStable => "\"verdict\":\"stable\"".to_owned(),
        PhaseStabilityVerdict::CertifiedUnstable { trial, distance } => {
            let trial: Vec<String> = trial
                .fractions()
                .iter()
                .map(|x| format!("\"{x}\""))
                .collect();
            let phases = if model.segments().len() == 2 {
                let [first, second] = coexisting_phases(&model, &feed)?;
                format!("\"phases\":[{},{}]", phase(&first), phase(&second))
            } else {
                format!("\"note\":{}", quote(NOT_CALCULATED))
            };
            format!(
                "\"verdict\":\"splits\",{phases},\"trial_composition\":[{}],\"tangent_plane_distance\":[{:e},{:e}]",
                trial.join(","),
                distance.lo(),
                distance.hi()
            )
        }
    };
    let local = match result.curvature() {
        LocalCurvature::Convex => "convex",
        LocalCurvature::Spinodal => "spinodal",
        LocalCurvature::Unresolved => "unresolved",
    };
    let transient = result
        .require_downhill_transport()
        .map_or_else(|e| format!("\"{}\"", e.code), |()| "null".to_owned());
    Ok(format!(
        "{{\"schema\":\"{SCHEMA}\",\"model\":\"flory-huggins\",\"parameter_source\":{},\"colour\":\"Estimated\",\
         \"admitted\":false,{verdict},\"local_curvature\":\"{local}\",\"transient_refusal\":{transient},\
         \"boxes_checked\":{}}}",
        quote(&source),
        result.boxes_checked()
    ))
}

/// One phase: the volume fraction of each component in it, and its part of the whole volume.
fn phase(phase: &BinaryPhase) -> String {
    let range = |x: Interval| format!("{{\"lo\":{},\"hi\":{}}}", x.lo(), x.hi());
    let [one, two] = phase.fractions;
    format!(
        "{{\"component_1\":{},\"component_2\":{},\"share_of_volume\":{}}}",
        range(one),
        range(two),
        range(phase.share)
    )
}

/// A JSON string literal.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
