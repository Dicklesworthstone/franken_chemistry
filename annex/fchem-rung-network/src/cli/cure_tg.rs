//! Sourced DiBenedetto Tg(p) as one bounded JSON command, without a cure-time law.

use super::bound_pu;

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, take};
use bound_pu::{set_once, sourced};
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_network::{DiBenedettoModel, DiBenedettoValidity, TgParameter, TgPrediction};

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let result = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let mut cursor = 0;
    let mut uncured = None;
    let mut fully_cured = None;
    let mut lambda = None;
    let mut validity = None;
    let mut conversion = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--uncured-tg-k" | "--fully-cured-tg-k" => {
                let fields = take(arguments, &mut cursor, 6, flag)?;
                let parameter = TgParameter::new(&fields[5], &fields[4], sourced(&fields[..4])?)
                    .map_err(|mut refused| {
                        refused.reason = format!("{flag}: {}", refused.reason);
                        refused
                    })?;
                let slot = if flag == "--uncured-tg-k" {
                    &mut uncured
                } else {
                    &mut fully_cured
                };
                set_once(slot, parameter, flag)?;
            }
            "--lambda" | "--conversion" => {
                let value = sourced(take(arguments, &mut cursor, 4, flag)?)?;
                let slot = if flag == "--lambda" {
                    &mut lambda
                } else {
                    &mut conversion
                };
                set_once(slot, value, flag)?;
            }
            "--validity" => {
                let fields = take(arguments, &mut cursor, 4, flag)?;
                if fields[0] != "single-phase-thermoset" {
                    return Err(invalid(
                        "DiBenedetto validity requires single-phase-thermoset during cure; multiphase, blend and degradation cases require another provider",
                    ));
                }
                let domain = DiBenedettoValidity::single_phase_thermoset_cure(
                    RationalInterval::new(fields[1].parse()?, fields[2].parse()?)?,
                    &fields[3],
                )?;
                set_once(&mut validity, domain, flag)?;
            }
            _ => return Err(invalid(format!("unknown cure-Tg option {flag:?}"))),
        }
    }
    let model = DiBenedettoModel::new(
        uncured.ok_or_else(|| missing("--uncured-tg-k"))?,
        fully_cured.ok_or_else(|| missing("--fully-cured-tg-k"))?,
        lambda.ok_or_else(|| missing("--lambda"))?,
        validity.ok_or_else(|| missing("--validity"))?,
    )?;
    let prediction = model.predict(conversion.ok_or_else(|| missing("--conversion"))?)?;
    Ok(prediction_json(&prediction))
}

fn sourced_json(value: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        bound_pu::pu::quantity(value.bounds(), unit),
        string(bound_pu::pu::origin(value.kind())),
        string(value.source()),
    )
}

fn parameter_json(value: &TgParameter) -> String {
    format!(
        r#"{{"scope":{},"method":{},"temperature":{}}}"#,
        string(value.scope()),
        string(value.method()),
        sourced_json(value.temperature_k(), "K"),
    )
}

fn prediction_json(prediction: &TgPrediction) -> String {
    let model = prediction.model();
    format!(
        concat!(
            r#"{{"schema":"fchem.cure-tg.v1","ok":true,"authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""model":"DiBenedetto","parameters":{{"uncured_tg":{},"fully_cured_tg":{},"lambda":{}}},"#,
            r#""validity":{{"material":"single-phase thermoset","process":"during cure","conversion_domain":{},"source":{},"status":"declared applicability, not validation"}},"#,
            r#""conversion":{},"normalized_shift":{},"predicted_tg":{},"#,
            r#""numerics":"exact rational envelope over full parameter and conversion supports","#,
            r#""uncertainty":"Cartesian support; no joint probability law or physical model-error bound inferred","#,
            r#""cure_time":null,"vitrification_event":null,"plateau_premise":"predicted Tg is Derived and cannot substitute for a method-keyed measured Tg band"}}"#
        ),
        parameter_json(model.uncured()),
        parameter_json(model.fully_cured()),
        sourced_json(model.lambda(), "1"),
        bound_pu::pu::quantity(model.validity().conversion(), "1"),
        string(model.validity().source()),
        sourced_json(prediction.conversion(), "1"),
        bound_pu::pu::quantity(prediction.normalized_shift(), "1"),
        sourced_json(prediction.temperature_k(), "K"),
    )
}

fn help_json() -> String {
    let flags = [
        "--uncured-tg-k LOW HIGH KIND SOURCE METHOD SCOPE",
        "--fully-cured-tg-k LOW HIGH KIND SOURCE METHOD SCOPE (same method and family/phase)",
        "--lambda LOW HIGH KIND SOURCE (full support in (0,1])",
        "--validity single-phase-thermoset LOW HIGH SOURCE (declared conversion domain in [0,1])",
        "--conversion LOW HIGH KIND SOURCE (same reacted-group definition as parameter calibration)",
    ];
    format!(
        r#"{{"schema":"fchem.cure-tg.help.v1","flags":{},"number_format":"exact integer, decimal or rational","input_kinds":["measurement","specification","illustrative"],"claim":"Estimated; unadmitted; no cure-time or vitrification prediction"}}"#,
        design::strings(flags.into_iter()),
    )
}
