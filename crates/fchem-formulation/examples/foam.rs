#![forbid(unsafe_code)]

//! Conditional water-blown PU balance and joint final-after-CO2 composition.

#[allow(dead_code)]
#[path = "bound_pu.rs"]
pub(crate) mod bound_pu;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take};
use bound_pu::pu::{origin, quantity, receipt_json};
use bound_pu::{parse_binding, set_once, sourced};
use fchem_elements::{Rational, Result};
use fchem_formulation::QuantityInput;
use fchem_formulation::bound_pu::compile_bound_pu;
use fchem_formulation::foam::{FoamGasSupport, WaterReaction};
use fchem_formulation::realized::{FoamComposition, FoamEnclosure, FoamRealization};
use std::process::ExitCode;

fn main() -> ExitCode {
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

struct FoamOptions<'a> {
    reaction: WaterReaction,
    retained: QuantityInput,
    point: Option<(Rational, Rational)>,
    bound_arguments: &'a [String],
}

impl<'a> FoamOptions<'a> {
    fn parse(arguments: &'a [String]) -> Result<Self> {
        let mut cursor = 0;
        let mut reaction = None;
        let mut loss_model = None;
        let mut retained = None;
        let mut point = None;
        let bound_arguments = loop {
            let flag = arguments.get(cursor).ok_or_else(|| missing("--bound-pu"))?;
            cursor += 1;
            match flag.as_str() {
                "--bound-pu" => break &arguments[cursor..],
                "--water-reaction" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    if value != "exhaust-limiting-reagent" {
                        return Err(invalid(
                            "supported water reaction is exhaust-limiting-reagent",
                        ));
                    }
                    set_once(&mut reaction, WaterReaction::ExhaustLimitingReagent, flag)?;
                }
                "--loss-model" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    if value != "co2-only" {
                        return Err(invalid("supported final mass loss model is co2-only"));
                    }
                    set_once(&mut loss_model, (), flag)?;
                }
                "--retained-co2-fraction" => {
                    let fields = take(arguments, &mut cursor, 4, flag)?;
                    set_once(&mut retained, sourced(fields)?, flag)?;
                }
                "--point" => {
                    let fields = take(arguments, &mut cursor, 2, flag)?;
                    set_once(&mut point, (fields[0].parse()?, fields[1].parse()?), flag)?;
                }
                _ => return Err(invalid(format!("unknown foam option {flag:?}"))),
            }
        };
        loss_model.ok_or_else(|| missing("--loss-model"))?;
        Ok(Self {
            reaction: reaction.ok_or_else(|| missing("--water-reaction"))?,
            retained: retained.ok_or_else(|| missing("--retained-co2-fraction"))?,
            point,
            bound_arguments,
        })
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let options = FoamOptions::parse(arguments)?;
    let (batch, binding, design_args) = parse_binding(options.bound_arguments)?;
    let (recipe, route) = design::parse(design_args)?;
    let pu = compile_bound_pu(&recipe, batch, &binding)?;
    let gas = FoamGasSupport::from_bound(&pu, options.reaction, options.retained)?;
    let (slot, composition) = FoamComposition::from_batch(&gas)?;
    let point = match options.point {
        Some((escaped, share)) => point_json(escaped, share, composition.evaluate(escaped, share)?),
        None => "null".to_owned(),
    };
    let design_record = design::design_json(design_args, &recipe, &route)?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.foam.v1","ok":true,"authority":"unadmitted","scope":"conditional arithmetic","#,
            r#""bound_pu":{},"gas":{},"composition":{},"point":{}}}"#
        ),
        bound_pu::balance_json(&pu, design_record),
        gas_json(&gas),
        composition_json(&composition, slot, composition.marginals()?),
        point,
    ))
}

fn gas_json(gas: &FoamGasSupport) -> String {
    let retained = gas.retained_fraction();
    format!(
        concat!(
            r#"{{"water_reaction":"exhaust-limiting-reagent","loss_model":"co2-only","#,
            r#""retained_co2_fraction":{{"quantity":{},"origin":{},"source":{}}},"#,
            r#""supplied_nco":{},"nonwater_demand":{},"water_extent":{},"#,
            r#""generated_co2":{},"retained_co2":{},"escaped_co2":{},"generation_receipt":{}}}"#
        ),
        quantity(retained.bounds(), "1"),
        string(origin(retained.kind())),
        string(retained.source()),
        quantity(gas.supplied_nco_equivalents(), "eq"),
        quantity(gas.nonwater_demand_equivalents(), "eq"),
        quantity(gas.water_extent_mol(), "mol"),
        quantity(gas.generated_co2_mass_g(), "g"),
        quantity(gas.retained_co2_mass_g(), "g"),
        quantity(gas.escaped_co2_mass_g(), "g"),
        receipt_json(gas.generation_receipt())
    )
}

fn composition_json(
    composition: &FoamComposition,
    slot: Option<&str>,
    bounds: FoamEnclosure,
) -> String {
    format!(
        concat!(
            r#"{{"basis":"final-after-co2","capsule_slot":{},"feed_mass_g":{},"capsule_mass_g":{},"#,
            r#""joint_support":{{"escaped_co2_mass":{},"capsule_core_share":{},"law":null}},"#,
            r#""enclosure":{{"class":{},"method":{},"status":{},"denominator_lower_g":{},"residual_gap":"{}"}},"#,
            r#""marginals":{{"final_mass":{},"capsule_fraction":{},"core_fraction":{},"shell_fraction":{},"matrix_fraction":{}}}}}"#
        ),
        slot.map_or_else(|| "null".to_owned(), string),
        string(&composition.feed_mass_g().to_string()),
        string(&composition.capsule_mass_g().to_string()),
        quantity(composition.escaped_co2_mass_g(), "g"),
        quantity(composition.capsule_core_share(), "1"),
        string(FoamEnclosure::EXPRESSION_CLASS),
        string(FoamEnclosure::METHOD),
        string(FoamEnclosure::STATUS),
        string(&bounds.final_mass_g.lo().to_string()),
        FoamEnclosure::RESIDUAL_OPTIMIZATION_GAP,
        quantity(bounds.final_mass_g, "g"),
        quantity(bounds.capsule_fraction, "1"),
        quantity(bounds.core_fraction, "1"),
        quantity(bounds.shell_fraction, "1"),
        quantity(bounds.matrix_fraction, "1")
    )
}

fn point_json(escaped: Rational, share: Rational, value: FoamRealization) -> String {
    format!(
        concat!(
            r#"{{"escaped_co2_g":"{}","capsule_core_share":"{}","final_mass_g":"{}","#,
            r#""core_mass_g":"{}","shell_mass_g":"{}","matrix_mass_g":"{}","#,
            r#""capsule_fraction":"{}","core_fraction":"{}","shell_fraction":"{}","matrix_fraction":"{}"}}"#
        ),
        escaped,
        share,
        value.final_mass_g,
        value.core_mass_g,
        value.shell_mass_g,
        value.matrix_mass_g,
        value.capsule_fraction,
        value.core_fraction,
        value.shell_fraction,
        value.matrix_fraction
    )
}

fn help_json() -> String {
    let flags = [
        "--water-reaction exhaust-limiting-reagent (two NCO equivalents per water molecule; allocation to nonwater sites can vary)",
        "--loss-model co2-only (all capsule material is retained; escaped CO2 is the only mass lost from the batch)",
        "--retained-co2-fraction LOW HIGH KIND SOURCE (fraction of generated CO2 remaining in the article)",
        "--point ESCAPED_CO2_G CAPSULE_CORE_SHARE (optional, one feasible joint composition on the declared support)",
        "--bound-pu BINDING_ARGUMENTS --design DESIGN_ARGUMENTS (for PCM foam declare one structured --pcm-slot with role pcm-capsule; ordinary foam uses zero capsule mass and zero core share)",
    ];
    format!(
        r#"{{"schema":"fchem.foam.help.v1","flags":{},"bound_pu":{}}}"#,
        strings(flags.into_iter()),
        bound_pu::help_json()
    )
}
