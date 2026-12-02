#![forbid(unsafe_code)]

//! Run the illustrative two-size PCM recharge control from plan §16.8.
//!
//! The complete journey stays in process: the native recharge command evaluates
//! the population and emits its source-preserving result. This fixture is not a
//! measured material card, scientific admission or product prediction.

#[allow(dead_code)]
#[path = "recharge.rs"]
mod recharge;

use std::process::ExitCode;

use fchem_elements::{Refusal, RefusalCode, Result};
use recharge::bound_pu::design::{self, CliOutcome};
use recharge::bound_pu::set_once;

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

/// Run the complete illustrative population, returning exactly one JSON record.
pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: concat!(
                r#"{"schema":"fchem.recharge.journey.help.v1","ok":true,"authority":"unadmitted","#,
                r#""scope":"illustrative two-size isothermal capsule population","flags":["#,
                r#""--time SECONDS (exact integer, decimal or rational; default 600; domain 0..30000)","#,
                r#""--surface (surface nucleation instead of volume nucleation)","#,
                r#""--growth-seconds SECONDS (positive exact linear-growth duration; default instantaneous)"],"#,
                r#""output":"one fchem.recharge.v1 result or fchem.refusal.v1 refusal","grants":[]}"#
            )
            .into(),
            exit_code: 0,
        };
    }
    match fixture_arguments(arguments) {
        Ok(fixture) => recharge::execute(&fixture),
        Err(error) => design::refused(error),
    }
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Use --help for the recharge control options; supply exact hold and growth times without changing the illustrative source declarations.",
    )
}

fn extend(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(values.iter().map(|value| (*value).to_owned()));
}

fn sourced(arguments: &mut Vec<String>, flag: &str, lo: &str, hi: &str, source: &str) {
    extend(arguments, &[flag, lo, hi, "illustrative", source]);
}

fn fixture_arguments(arguments: &[String]) -> Result<Vec<String>> {
    let mut cursor = 0;
    let mut time = None;
    let mut growth = None;
    let mut surface = false;
    while let Some(argument) = arguments.get(cursor) {
        cursor += 1;
        let (flag, inline_value) = match argument.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (argument.as_str(), None),
        };
        match flag {
            "--surface" if inline_value.is_none() => {
                if surface {
                    return Err(invalid("--surface may occur only once"));
                }
                surface = true;
            }
            "--time" | "--growth-seconds" => {
                let value = if let Some(value) = inline_value {
                    value
                } else {
                    let value = arguments
                        .get(cursor)
                        .ok_or_else(|| invalid(format!("{flag} requires a time in seconds")))?;
                    cursor += 1;
                    value
                };
                if value.is_empty() {
                    return Err(invalid(format!("{flag} requires a time in seconds")));
                }
                let target = if flag == "--time" {
                    &mut time
                } else {
                    &mut growth
                };
                set_once(target, value.to_owned(), flag)?;
            }
            _ => {
                return Err(invalid(format!(
                    "unknown recharge control option {argument:?}"
                )));
            }
        }
    }
    let time = time.as_deref().unwrap_or("600");
    let mut fixture = Vec::with_capacity(128);
    for (name, radius) in [("large", "0.000005"), ("small", "0.000001")] {
        extend(
            &mut fixture,
            &[
                "--class",
                name,
                "1/2",
                radius,
                radius,
                "illustrative",
                "synthetic size class",
                "same core and shell; no nucleant",
                "0",
            ],
        );
    }
    extend(&mut fixture, &["--reference-radius-m", "0.000005"]);
    let (volume_rate, surface_rate) = if surface {
        ("0", "1/60")
    } else {
        ("1/60", "0")
    };
    sourced(
        &mut fixture,
        "--volume-rate",
        volume_rate,
        volume_rate,
        "synthetic rate at 5 micrometers",
    );
    sourced(
        &mut fixture,
        "--surface-rate",
        surface_rate,
        surface_rate,
        "synthetic rate at 5 micrometers",
    );
    sourced(
        &mut fixture,
        "--nucleant-rate",
        "0",
        "0",
        "synthetic absent nucleant contribution",
    );
    extend(
        &mut fixture,
        &[
            "--rate-temperature-domain",
            "294",
            "296",
            "--rate-radius-domain",
            "0.000001",
            "0.000005",
        ],
    );
    if let Some(growth) = growth.as_deref() {
        extend(
            &mut fixture,
            &[
                "--growth",
                "linear",
                growth,
                growth,
                "illustrative",
                "synthetic finite growth",
                "294",
                "296",
            ],
        );
    } else {
        extend(&mut fixture, &["--growth", "instantaneous"]);
    }
    extend(
        &mut fixture,
        &[
            "--driving-temperature",
            "core",
            "--thermal-temperature-domain",
            "294",
            "296",
            "--thermal-hold-domain",
            "0",
            "30000",
        ],
    );
    sourced(
        &mut fixture,
        "--feedback-ratio",
        "0.001",
        "0.002",
        "illustrative low-loading latent feedback",
    );
    sourced(
        &mut fixture,
        "--relaxation-ratio",
        "0.001",
        "0.002",
        "illustrative fast core shell matrix equilibration",
    );
    extend(
        &mut fixture,
        &[
            "--thermal-limits",
            "0.01",
            "0.01",
            "illustrative small-ratio tolerances, not admission",
        ],
    );
    sourced(
        &mut fixture,
        "--temperature-k",
        "295",
        "295",
        "synthetic isothermal hold",
    );
    sourced(
        &mut fixture,
        "--time-s",
        time,
        time,
        "selected illustrative hold",
    );
    sourced(
        &mut fixture,
        "--latent-capacity-j",
        "1000",
        "1000",
        "synthetic initial latent capacity",
    );
    Ok(fixture)
}
