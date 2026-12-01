#![forbid(unsafe_code)]

//! Source-qualified composite, cellular and ideal sensible-heat contact diagnostics.

#[path = "thermal/cellular.rs"]
mod cellular;

#[allow(dead_code)]
#[path = "../../fchem-formulation/examples/bound_pu.rs"]
pub(crate) mod bound_pu;

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take};
use bound_pu::pu::{origin, quantity};
use bound_pu::{set_once, sourced};
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::conductivity::{self, ConductivityBounds, ConductivityInput};
use fchem_rung_meso::contact::{ContactResult, ThermalBody, ideal_contact};
use fs_ivl::Interval;

fn main() -> ExitCode {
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
    let operation = arguments
        .first()
        .ok_or_else(|| missing("conductivity, contact or cellular"))?;
    if (arguments.len() == 1 && matches!(operation.as_str(), "--help" | "-h"))
        || (arguments.len() == 2
            && matches!(operation.as_str(), "conductivity" | "contact" | "cellular")
            && matches!(arguments[1].as_str(), "--help" | "-h"))
    {
        return Ok(help_json());
    }
    match operation.as_str() {
        "conductivity" => conductivity_command(&arguments[1..]),
        "contact" => contact_command(&arguments[1..]),
        "cellular" => cellular::command(&arguments[1..]),
        _ => Err(invalid(format!("unknown thermal operation {operation:?}"))),
    }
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
            _ => return Err(invalid(format!("unknown contact option {flag:?}"))),
        };
        set_once(target, sourced(take(arguments, cursor, 4, flag)?)?, flag)
    }

    fn build(self, body: &str) -> Result<ThermalBody> {
        ThermalBody::new(
            self.k.ok_or_else(|| missing(&format!("--{body}-k")))?,
            self.rho.ok_or_else(|| missing(&format!("--{body}-rho")))?,
            self.cp.ok_or_else(|| missing(&format!("--{body}-cp")))?,
            self.temperature_domain
                .ok_or_else(|| missing(&format!("--{body}-temperature-domain")))?,
        )
    }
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
            set_once(
                target,
                sourced(take(arguments, &mut cursor, 4, flag)?)?,
                flag,
            )?;
        }
    }
    let result = ideal_contact(
        &body1.build("body1")?,
        &body2.build("body2")?,
        temperature1.ok_or_else(|| missing("--temperature1-k"))?,
        temperature2.ok_or_else(|| missing("--temperature2-k"))?,
        time.ok_or_else(|| missing("--time-s"))?,
    )?;
    Ok(contact_json(&result))
}

pub(crate) fn sourced_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

pub(crate) fn interval_json(value: Interval, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        value.lo(),
        value.hi(),
        string(unit),
    )
}

pub(crate) fn conductivity_json(result: &ConductivityBounds) -> String {
    let input = result.input();
    let assumptions = strings(
        [
            "two isotropic phases in three dimensions",
            "phase fraction is by volume",
            "positive constant constituent conductivities",
            "independent declared input supports",
            "no interface resistance, convection, radiation or phase transition",
        ]
        .into_iter(),
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"conductivity","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"conditional composite model bounds","model":{{"assumptions":{},"enclosure_arithmetic":"checked rational","enclosure_support":"independent input box"}},"#,
            r#""inputs":{{"phase1_k":{},"phase2_k":{},"phase2_volume_fraction":{}}},"#,
            r#""conductivity":{{"wiener_series":{},"hashin_shtrikman_lower":{},"maxwell_phase1_continuous":{},"maxwell_phase2_continuous":{},"hashin_shtrikman_upper":{},"wiener_parallel":{},"hashin_shtrikman_enclosure":{}}}}}"#
        ),
        assumptions,
        sourced_json(input.phase1_k(), "W/(m K)"),
        sourced_json(input.phase2_k(), "W/(m K)"),
        sourced_json(input.phase2_volume_fraction(), "1"),
        quantity(result.wiener_series(), "W/(m K)"),
        quantity(result.hashin_shtrikman_lower(), "W/(m K)"),
        quantity(result.maxwell_phase1_continuous(), "W/(m K)"),
        quantity(result.maxwell_phase2_continuous(), "W/(m K)"),
        quantity(result.hashin_shtrikman_upper(), "W/(m K)"),
        quantity(result.wiener_parallel(), "W/(m K)"),
        quantity(result.enclosure(), "W/(m K)"),
    )
}

pub(crate) fn body_json(body: &ThermalBody) -> String {
    format!(
        r#"{{"conductivity":{},"density":{},"sensible_specific_heat":{},"declared_temperature_domain":{}}}"#,
        sourced_json(body.k_w_m_k(), "W/(m K)"),
        sourced_json(body.rho_kg_m3(), "kg/m^3"),
        sourced_json(body.cp_j_kg_k(), "J/(kg K)"),
        quantity(body.valid_temperature_k(), "K"),
    )
}

/// Complete standalone diagnostic record, also reusable by a bound recipe command.
pub(crate) fn contact_json(result: &ContactResult) -> String {
    let assumptions = strings(
        [
            "homogeneous semi-infinite bodies",
            "constant sensible properties across both initial-temperature supports",
            "perfect thermal contact",
            "independent declared input supports",
            "no phase change, contact resistance, convection, radiation or perfusion",
        ]
        .into_iter(),
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"contact","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""scope":"ideal semi-infinite constant-sensible-property contact diagnostic","admitted":false,"#,
            r#""model":{{"assumptions":{},"product_prediction":false,"latent_heat_model":false,"duration_forecast":false,"heat_sign":"positive from body1 into body2","diffusion_length_convention":"sqrt(alpha*time), a characteristic scale rather than a sharp front"}},"#,
            r#""inputs":{{"body1":{},"body2":{},"temperature1":{},"temperature2":{},"time":{}}},"#,
            r#""properties":{{"body1_effusivity":{},"body2_effusivity":{},"body1_diffusivity":{},"body2_diffusivity":{}}},"#,
            r#""contact":{{"contact_temperature":{},"heat_flux_into_body2":{},"cumulative_heat_into_body2":{},"diffusion_length_body1":{},"diffusion_length_body2":{}}}}}"#
        ),
        assumptions,
        body_json(result.body1()),
        body_json(result.body2()),
        sourced_json(result.temperature1_k(), "K"),
        sourced_json(result.temperature2_k(), "K"),
        sourced_json(result.time_s(), "s"),
        interval_json(result.body1().effusivity(), "W s^(1/2)/(m^2 K)"),
        interval_json(result.body2().effusivity(), "W s^(1/2)/(m^2 K)"),
        quantity(result.body1().diffusivity_m2_s(), "m^2/s"),
        quantity(result.body2().diffusivity_m2_s(), "m^2/s"),
        interval_json(result.contact_temperature_k(), "K"),
        interval_json(result.heat_flux_into_body2_w_m2(), "W/m^2"),
        interval_json(result.cumulative_heat_into_body2_j_m2(), "J/m^2"),
        interval_json(result.penetration_body1_m(), "m"),
        interval_json(result.penetration_body2_m(), "m"),
    )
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
            r#"{{"schema":"fchem.thermal.help.v1","operations":{{"conductivity":{},"contact":{},"cellular":{}}},"source_kinds":["specification","measurement","illustrative"],"#,
            r#""numeric_encoding":"finite integer, decimal with leading digit, or rational","scope":"conditional composite bounds, cellular scaling and ideal contact diagnostics; no product, latent-heat or duration claim"}}"#
        ),
        conductivity,
        contact,
        strings(cellular::HELP.iter().copied()),
    )
}
