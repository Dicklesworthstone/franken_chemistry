//! Population recharge against one explicitly charged finite thermal receiver.
use super::{bound_pu, coupled_recharge as coupled};
use crate::pcm_coupled::{
    FiniteBath, FiniteBathRecharge, FiniteBathStage, coupled_recharge_finite_bath,
};
use bound_pu::design::{self, CliOutcome, invalid, missing, string, take};
use bound_pu::{set_once, sourced};
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};
use std::collections::BTreeMap;
use std::process::ExitCode;

/// The options of a receiver that warms up. They come before the population.
pub const RECEIVER_OPTIONS: [&str; 6] = [
    "--bath-capacity-j-k LO HI KIND SOURCE",
    "--bath-initial-temperature-k LO HI KIND SOURCE",
    "--bath-temperature-domain MIN_K MAX_K",
    "--bath-assumption TEXT",
    "--contact-stage LABEL DURATION_LO DURATION_HI KIND SOURCE G_LO G_HI KIND SOURCE",
    "--population COUPLED_POPULATION_ARGUMENTS",
];

pub struct PreparedFiniteBath {
    pub population: coupled::PreparedCoupled,
    pub bath: FiniteBath,
    pub stages: Vec<FiniteBathStage>,
}

pub fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    let result = (|| {
        design::bounded_arguments(arguments)?;
        if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
            return Ok(help_json());
        }
        let prepared = prepare(arguments)?;
        let trajectory = coupled_recharge_finite_bath(
            &prepared.population.population,
            &prepared.bath,
            &prepared.stages,
            prepared.population.controls,
        )?;
        Ok(report(
            &trajectory,
            &prepared.population.growth_declarations,
        ))
    })();
    match result {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

/// Receiver options precede a mandatory --population boundary. The population
/// tail uses the existing authored coupled-recharge grammar without fixed bath stages.
pub fn prepare(arguments: &[String]) -> Result<PreparedFiniteBath> {
    design::bounded_arguments(arguments)?;
    let mut cursor = 0;
    let mut receiver = ReceiverArguments::default();
    let population_arguments = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--population"))?;
        if flag == "--population" {
            break &arguments[cursor + 1..];
        }
        receiver.take(arguments, &mut cursor)?;
    };
    let (bath, stages) = receiver.finish()?;
    let population = coupled::prepare(population_arguments)?;
    if !population.stages.is_empty() {
        return Err(invalid(
            "a finite receiver cannot accept --stage bath temperatures; use --contact-stage and retain the same evolving receiver",
        ));
    }
    Ok(PreparedFiniteBath {
        population,
        bath,
        stages,
    })
}

/// Parse a receiver declaration without supplying a separate manual population.
/// Recipe consumers use the same sourced quantities and contact-stage grammar,
/// then bind this receiver to their conserved thermal inventory.
pub fn prepare_receiver(arguments: &[String]) -> Result<(FiniteBath, Vec<FiniteBathStage>)> {
    design::bounded_arguments(arguments)?;
    let mut cursor = 0;
    let mut receiver = ReceiverArguments::default();
    while cursor < arguments.len() {
        receiver.take(arguments, &mut cursor)?;
    }
    receiver.finish()
}

#[derive(Default)]
struct ReceiverArguments {
    capacity: Option<QuantityInput>,
    initial: Option<QuantityInput>,
    domain: Option<RationalInterval>,
    declaration: Option<String>,
    stages: Vec<FiniteBathStage>,
}

impl ReceiverArguments {
    fn take(&mut self, arguments: &[String], cursor: &mut usize) -> Result<()> {
        let flag = arguments
            .get(*cursor)
            .ok_or_else(|| missing("receiver option"))?;
        *cursor += 1;
        match flag.as_str() {
            "--bath-capacity-j-k" | "--bath-initial-temperature-k" => {
                let values = take(arguments, cursor, 4, flag)?;
                if flag == "--bath-capacity-j-k" {
                    set_once(&mut self.capacity, sourced(values)?, flag)?;
                } else {
                    set_once(&mut self.initial, coupled::kelvin(flag, values)?, flag)?;
                }
            }
            "--bath-temperature-domain" => {
                let values = take(arguments, cursor, 2, flag)?;
                set_once(
                    &mut self.domain,
                    super::in_kelvin(
                        flag,
                        RationalInterval::new(values[0].parse()?, values[1].parse()?)?,
                    )?,
                    flag,
                )?;
            }
            "--bath-assumption" => {
                set_once(
                    &mut self.declaration,
                    take(arguments, cursor, 1, flag)?[0].clone(),
                    flag,
                )?;
            }
            "--contact-stage" => {
                let values = take(arguments, cursor, 9, flag)?;
                self.stages.push(FiniteBathStage::new(
                    &values[0],
                    sourced(&values[1..5])?,
                    sourced(&values[5..9])?,
                )?);
            }
            _ => {
                return Err(invalid(format!(
                    "unknown finite-bath option {flag:?}; population declarations follow --population"
                )));
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<(FiniteBath, Vec<FiniteBathStage>)> {
        let bath = FiniteBath::new(
            self.capacity
                .ok_or_else(|| missing("--bath-capacity-j-k"))?,
            self.initial
                .ok_or_else(|| missing("--bath-initial-temperature-k"))?,
            self.domain
                .ok_or_else(|| missing("--bath-temperature-domain"))?,
            self.declaration
                .ok_or_else(|| missing("--bath-assumption"))?,
        )?;
        Ok((bath, self.stages))
    }
}

fn input(value: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{},"input_kind":{},"source":{}}}"#,
        string(&value.bounds().lo().to_string()),
        string(&value.bounds().hi().to_string()),
        string(unit),
        string(match value.kind() {
            InputKind::Command => "command",
            InputKind::Specification => "specification",
            InputKind::Measurement => "measurement",
            InputKind::Illustrative => "illustrative",
            InputKind::Derived => "derived",
        }),
        string(value.source()),
    )
}

pub fn report(result: &FiniteBathRecharge, growth: &BTreeMap<String, String>) -> String {
    let bath = result.bath();
    let stages = result.stages().iter().zip(result.traces()).map(|(stage, trace)| {
        format!(
            concat!(
                r#"{{"label":{},"duration":{},"conductance":{},"specimen":{},"#,
                r#""bath_temperature_k":{},"bath_temperature_change_k":{},"bath_sensible_energy_change_j":{},"bath_energy_residual_j":{},"joint_energy_residual_j":{}}}"#,
            ),
            string(stage.label()), input(stage.duration_s(), "s"), input(stage.conductance_w_k(), "W/K"),
            coupled::trace_json(&trace.specimen), trace.bath_temperature_k, trace.bath_temperature_change_k,
            trace.bath_sensible_energy_change_j, trace.bath_energy_residual_j, trace.joint_energy_residual_j,
        )
    }).collect::<Vec<_>>().join(",");
    let scientific = coupled::report_trajectory(
        result.population(),
        result.controls(),
        format!("[{stages}]"),
        growth,
    );
    format!(
        concat!(
            r#"{{"schema":"fchem.finite-bath-recharge.v1","ok":true,"model_status":"Estimated","admitted":false,"grants":[],"#,
            r#""bath":{{"heat_capacity":{},"initial_temperature":{},"temperature_domain":{{"lo":{},"hi":{},"unit":"K"}},"declaration":{}}},"#,
            r#""coupled":{},"energy_contract":"specimen sensible change + receiver sensible change = released crystallization heat; receiver exchange is internal", "#,
            r#""limitations":"One well-mixed finite receiver with constant sourced sensible capacity; no external heating, receiver replacement, evaporation or phase change. The receiver and specimen temperatures continue across contact stages. Local numerical estimates do not enclose model or physical uncertainty."}}"#,
        ),
        input(bath.sensible_heat_capacity_j_k(), "J/K"),
        input(bath.initial_temperature_k(), "K"),
        string(&bath.valid_temperature_k().lo().to_string()),
        string(&bath.valid_temperature_k().hi().to_string()),
        string(bath.declaration()),
        scientific,
    )
}

fn help_json() -> String {
    format!(
        concat!(
            r#"{{"kind":"help","example":"finite_bath_recharge","model_status":"Estimated","admitted":false,"grants":[],"#,
            r#""quantity_syntax":"LO HI KIND SOURCE; explicitly sourced point values, no implicit midpoint", "#,
            r#""required":[{}],"#,
            r#""scope":"The population tail uses coupled_recharge --help, without --stage. Every contact stage keeps the same receiver and accumulated temperature; it declares duration and conductance only. Supply every population, growth, thermal and numerical input explicitly. The thermal pair is isolated from any external bath.","population_help":{}}}"#,
        ),
        RECEIVER_OPTIONS.map(string).join(","),
        coupled::execute(&["--help".into()]).output,
    )
}
