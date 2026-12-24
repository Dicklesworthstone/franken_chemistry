//! Source-qualified composite, cellular and ideal sensible-heat contact diagnostics.

mod cellular;

use super::{bound_pu, json};

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, strings, take};
use bound_pu::{set_once, sourced};
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::conductivity::{self, ConductivityInput};
use fchem_rung_meso::contact::{ThermalBody, ideal_contact};
use json::{conductivity_json, contact_json, sourced_json};

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

/// Success, help and typed refusals are each exactly one JSON record.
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
    let (operation, options) = arguments
        .split_first()
        .ok_or_else(|| missing("conductivity, properties, contact or cellular"))?;
    let command: fn(&[String]) -> Result<String> = match operation.as_str() {
        "--help" | "-h" if options.is_empty() => return Ok(help_json()),
        "conductivity" => conductivity_command,
        "properties" => properties_command,
        "contact" => contact_command,
        "cellular" => cellular::command,
        _ => return Err(invalid(format!("unknown thermal operation {operation:?}"))),
    };
    if matches!(options, [flag] if matches!(flag.as_str(), "--help" | "-h")) {
        return Ok(help_json());
    }
    command(options)
}

fn conductivity_command(arguments: &[String]) -> Result<String> {
    let mut cursor = 0;
    let mut phase1 = None;
    let mut phase2 = None;
    let mut fraction = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        let target = match flag.as_str() {
            "--phase1-k" => &mut phase1,
            "--phase2-k" => &mut phase2,
            "--phase2-volume-fraction" => &mut fraction,
            _ => return Err(invalid(format!("unknown conductivity option {flag:?}"))),
        };
        set_once(
            target,
            sourced(take(arguments, &mut cursor, 4, flag)?)?,
            flag,
        )?;
    }
    let input = ConductivityInput::new(
        phase1.ok_or_else(|| missing("--phase1-k"))?,
        phase2.ok_or_else(|| missing("--phase2-k"))?,
        fraction.ok_or_else(|| missing("--phase2-volume-fraction"))?,
    )?;
    Ok(conductivity_json(&conductivity::evaluate(&input)?))
}

#[derive(Default)]
struct BodyOptions {
    k: Option<QuantityInput>,
    rho: Option<QuantityInput>,
    cp: Option<QuantityInput>,
    temperature_domain: Option<RationalInterval>,
}

impl BodyOptions {
    fn parse_field(
        &mut self,
        field: &str,
        arguments: &[String],
        cursor: &mut usize,
        flag: &str,
    ) -> Result<()> {
        if field == "temperature-domain" {
            let values = take(arguments, cursor, 2, flag)?;
            return set_once(
                &mut self.temperature_domain,
                RationalInterval::new(values[0].parse()?, values[1].parse()?)?,
                flag,
            );
        }
        let target = match field {
            "k" => &mut self.k,
            "rho" => &mut self.rho,
            "cp" => &mut self.cp,
            _ => return Err(invalid(format!("unknown thermal body option {flag:?}"))),
        };
        set_once(target, sourced(take(arguments, cursor, 4, flag)?)?, flag)
    }

    fn build(self, prefix: &str) -> Result<ThermalBody> {
        let body = ThermalBody::new(
            self.k.ok_or_else(|| missing(&format!("--{prefix}k")))?,
            self.rho.ok_or_else(|| missing(&format!("--{prefix}rho")))?,
            self.cp.ok_or_else(|| missing(&format!("--{prefix}cp")))?,
            self.temperature_domain
                .ok_or_else(|| missing(&format!("--{prefix}temperature-domain")))?,
        )?;
        super::in_si_units(body, prefix)
    }
}

fn properties_command(arguments: &[String]) -> Result<String> {
    let mut cursor = 0;
    let mut body = BodyOptions::default();
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        let field = flag
            .strip_prefix("--")
            .ok_or_else(|| invalid(format!("expected a property flag, got {flag:?}")))?;
        body.parse_field(field, arguments, &mut cursor, flag)?;
    }
    Ok(json::properties_json(&body.build("")?))
}

fn contact_command(arguments: &[String]) -> Result<String> {
    let mut cursor = 0;
    let mut body1 = BodyOptions::default();
    let mut body2 = BodyOptions::default();
    let mut temperature1 = None;
    let mut temperature2 = None;
    let mut time = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        if let Some(field) = flag.strip_prefix("--body1-") {
            body1.parse_field(field, arguments, &mut cursor, flag)?;
        } else if let Some(field) = flag.strip_prefix("--body2-") {
            body2.parse_field(field, arguments, &mut cursor, flag)?;
        } else {
            let target = match flag.as_str() {
                "--temperature1-k" => &mut temperature1,
                "--temperature2-k" => &mut temperature2,
                "--time-s" => &mut time,
                _ => return Err(invalid(format!("unknown contact option {flag:?}"))),
            };
            let value = sourced(take(arguments, &mut cursor, 4, flag)?)?;
            if flag != "--time-s" {
                super::in_kelvin(flag, value.bounds())?;
            }
            set_once(target, value, flag)?;
        }
    }
    let result = ideal_contact(
        &body1.build("body1-")?,
        &body2.build("body2-")?,
        temperature1.ok_or_else(|| missing("--temperature1-k"))?,
        temperature2.ok_or_else(|| missing("--temperature2-k"))?,
        time.ok_or_else(|| missing("--time-s"))?,
    )?;
    Ok(contact_json(&result))
}

fn help_json() -> String {
    let conductivity = strings(
        [
            "--phase1-k LOW HIGH KIND SOURCE (W/(m K))",
            "--phase2-k LOW HIGH KIND SOURCE (W/(m K))",
            "--phase2-volume-fraction LOW HIGH KIND SOURCE (volume fraction, not mass fraction)",
        ]
        .into_iter(),
    );
    let properties = strings(
        [
            "--k LOW HIGH KIND SOURCE (bulk W/(m K))",
            "--rho LOW HIGH KIND SOURCE (bulk kg/m^3)",
            "--cp LOW HIGH KIND SOURCE (sensible J/(kg K))",
            "--temperature-domain LOW HIGH (K, declared constant-property range)",
        ]
        .into_iter(),
    );
    let contact = strings(
        [
            "--body1-k LOW HIGH KIND SOURCE and --body2-k LOW HIGH KIND SOURCE (W/(m K))",
            "--body1-rho LOW HIGH KIND SOURCE and --body2-rho LOW HIGH KIND SOURCE (kg/m^3)",
            "--body1-cp LOW HIGH KIND SOURCE and --body2-cp LOW HIGH KIND SOURCE (sensible J/(kg K))",
            "--body1-temperature-domain LOW HIGH and --body2-temperature-domain LOW HIGH (K; both domains must cover both initial-temperature supports)",
            "--temperature1-k LOW HIGH KIND SOURCE and --temperature2-k LOW HIGH KIND SOURCE (K)",
            "--time-s LOW HIGH KIND SOURCE (strictly positive seconds)",
        ]
        .into_iter(),
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.help.v1","operations":{{"conductivity":{},"properties":{},"contact":{},"cellular":{}}},"source_kinds":["specification","measurement","illustrative"],"#,
            r#""numeric_encoding":"finite integer, decimal with leading digit, or rational","scope":"conditional composite bounds, effusivity, diffusivity, cellular scaling and ideal contact diagnostics; no product, latent-heat or duration claim"}}"#
        ),
        conductivity,
        properties,
        contact,
        strings(cellular::HELP.iter().copied()),
    )
}
