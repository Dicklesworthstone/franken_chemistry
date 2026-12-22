//! Run the illustrative J0 network entirely through in-process Rust commands.
//! All fixture amounts use checked Rational arithmetic; no external interpreter
//! or child cargo process is needed to construct or evaluate the recipe.

use std::process::ExitCode;

use super::network;
use super::network::bound_pu::design::{self, CliOutcome, invalid, take};
use super::network::bound_pu::set_once;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::FormulationId;

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: help_json(),
            exit_code: 0,
        };
    }
    match prepare(arguments) {
        Ok(prepared) => network::execute(&prepared.network_arguments),
        Err(error) => design::refused(error),
    }
}

struct Options {
    conversion: RationalInterval,
    point: Option<Rational>,
    functionality: u32,
    scission: Option<RationalInterval>,
}

fn support(arguments: &[String], cursor: &mut usize, flag: &str) -> Result<RationalInterval> {
    let first = take(arguments, cursor, 1, flag)?[0].parse()?;
    let second = match arguments.get(*cursor) {
        Some(value) if !value.starts_with("--") && value != "-h" => {
            *cursor += 1;
            value.parse()?
        }
        _ => first,
    };
    if arguments
        .get(*cursor)
        .is_some_and(|value| !value.starts_with("--") && value != "-h")
    {
        return Err(invalid(format!(
            "{flag} takes one exact value or two interval endpoints"
        )));
    }
    RationalInterval::new(first, second)
}

impl Options {
    fn parse(arguments: &[String]) -> Result<Self> {
        design::bounded_arguments(arguments)?;
        let mut cursor = 0;
        let mut conversion = None;
        let mut point = None;
        let mut functionality = None;
        let mut scission = None;
        while let Some(flag) = arguments.get(cursor) {
            cursor += 1;
            match flag.as_str() {
                "--conversion" => set_once(
                    &mut conversion,
                    support(arguments, &mut cursor, flag)?,
                    flag,
                )?,
                "--scission" => {
                    set_once(&mut scission, support(arguments, &mut cursor, flag)?, flag)?
                }
                "--point" => set_once(
                    &mut point,
                    take(arguments, &mut cursor, 1, flag)?[0].parse()?,
                    flag,
                )?,
                "--isocyanate-functionality" => {
                    let value = take(arguments, &mut cursor, 1, flag)?[0]
                        .parse::<u32>()
                        .map_err(|_| invalid("--isocyanate-functionality must be 2 or 3"))?;
                    if !matches!(value, 2 | 3) {
                        return Err(invalid("--isocyanate-functionality must be 2 or 3"));
                    }
                    set_once(&mut functionality, value, flag)?;
                }
                _ => return Err(invalid(format!("unknown J0-network option {flag:?}"))),
            }
        }
        Ok(Self {
            conversion: conversion.unwrap_or(RationalInterval::point("0.95".parse()?)),
            point,
            functionality: functionality.unwrap_or(2),
            scission,
        })
    }
}

/// The immutable typed formulation identity is obtained from the Rust compiler,
/// never by parsing a serialized design response.
pub struct PreparedNetwork {
    pub formulation_id: FormulationId,
    pub network_arguments: Vec<String>,
}

fn append(arguments: &mut Vec<String>, fields: &[&str]) {
    arguments.extend(fields.iter().map(|field| (*field).to_owned()));
}

pub fn prepare(arguments: &[String]) -> Result<PreparedNetwork> {
    let options = Options::parse(arguments)?;
    let active_h = Rational::integer(70 * 112)
        .checked_div(Rational::integer(56105))?
        .checked_add(Rational::integer(10 * 330).checked_div(Rational::integer(56105))?)?
        .checked_add("0.06".parse::<Rational>()?.checked_div("9.0075".parse()?)?)?;
    let nco = active_h.checked_mul("1.05".parse()?)?;
    let isocyanate_g = nco.checked_mul("111.1".parse()?)?;
    let nco_percent = "4201.7"
        .parse::<Rational>()?
        .checked_div("111.1".parse()?)?;
    let batch_g = "120.11".parse::<Rational>()?.checked_add(isocyanate_g)?;
    let iso_mass = isocyanate_g.to_string();
    let mut recipe = vec!["--basis".to_owned(), "mass".to_owned()];
    let rows = [
        ("diol", "70", "polyol"),
        ("triol", "10", "crosslinker"),
        ("solvent", "40", "solvent"),
        ("catalyst", "0.05", "catalyst"),
        ("water", "0.06", "water"),
        ("isocyanate", iso_mass.as_str(), "isocyanate"),
    ];
    for (index, (name, grams, role)) in rows.into_iter().enumerate() {
        if role == "water" {
            append(
                &mut recipe,
                &["--molecule-slot", name, grams, role, "feed", "mix", "O"],
            );
            continue;
        }
        let grade = if name == "isocyanate" {
            format!("synthetic-B{}-EW111.1", options.functionality)
        } else {
            name.to_owned()
        };
        let digest = format!("{:02x}", index + 1).repeat(32);
        append(
            &mut recipe,
            &[
                "--slot",
                name,
                grams,
                role,
                "feed",
                "mix",
                "illustrative",
                &grade,
                "fixture-v1",
                &digest,
                "T-QUARANTINE",
            ],
        );
    }
    append(&mut recipe, &["--whole-feed", "--mix", "feed", "60", "300"]);
    let (formulation, _) = design::parse(&recipe)?;
    let formulation_id = formulation.id();
    let mut arguments = Vec::new();
    append(
        &mut arguments,
        &[
            "--conversion",
            &options.conversion.lo().to_string(),
            &options.conversion.hi().to_string(),
            "illustrative",
            "declared active-H conversion in the ideal J0-network control",
            "--functionality",
            "diol",
            "2",
            "illustrative diol functionality",
            "--functionality",
            "triol",
            "3",
            "illustrative triol functionality",
            "--functionality",
            "isocyanate",
            &options.functionality.to_string(),
            &format!(
                "hypothetical B{} population with fixed EW111.1 g/eq",
                options.functionality
            ),
            "--water-network",
            "bifunctional-linker",
        ],
    );
    if let Some(point) = options.point {
        append(&mut arguments, &["--point-conversion", &point.to_string()]);
    }
    if let Some(scission) = options.scission {
        append(
            &mut arguments,
            &[
                "--scission",
                &scission.lo().to_string(),
                &scission.hi().to_string(),
                "illustrative",
                "declared fraction of initially formed A-B bonds cleaved",
                "--scission-model",
                "uniform-independent-ab",
            ],
        );
    }
    append(
        &mut arguments,
        &[
            "--bound-pu",
            "--expect-formulation",
            &formulation_id.display(),
            "--batch-g",
            &batch_g.to_string(),
            "--index",
            "105",
            "--acid-convention",
            "exclude",
            "--oh",
            "diol",
            "112",
            "112",
            "illustrative",
            "plan 31.5 nominal diol OH number",
            "--oh",
            "triol",
            "330",
            "330",
            "illustrative",
            "plan 31.5 nominal triol OH number",
            "--nco",
            "isocyanate",
            &nco_percent.to_string(),
            &nco_percent.to_string(),
            "illustrative",
            "ideal-network control EW111.1 under PU-CONV-1",
            "--exclude",
            "solvent",
            "excluded from participating precursor inventory",
            "--exclude",
            "catalyst",
            "no reactive sites declared in this control",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "all participating water is in the commanded water slot",
            "--design",
        ],
    );
    arguments.extend(recipe);
    Ok(PreparedNetwork {
        formulation_id,
        network_arguments: arguments,
    })
}

fn help_json() -> String {
    let flags = [
        "--conversion LOW [HIGH] (exact active-H conversion; default 0.95)",
        "--point FRACTION (optional selected conversion within the declared support)",
        "--isocyanate-functionality 2|3 (hypothetical B functionality; default 2)",
        "--scission LOW [HIGH] (uniform independent loss of initially formed A-B bonds)",
    ];
    format!(
        r#"{{"schema":"fchem.j0-network.help.v1","flags":{},"fixture":"illustrative plan 31.5 precursor at index 105","authority":"unadmitted","claim":"conditional ideal-model estimates; no service-time prediction"}}"#,
        design::strings(flags.into_iter()),
    )
}
