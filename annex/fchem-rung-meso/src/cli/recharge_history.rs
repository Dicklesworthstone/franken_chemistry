//! Native synthetic two-size population journey through a prescribed history.
//! Real sourced populations and per-class stage cards use the library API.

use super::{bound_pu, json};

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, string, strings, take};
use bound_pu::pu::quantity;
use bound_pu::set_once;
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_history::{
    HistoryKinetics, HistoryRecharge, HistorySegment, MAX_HISTORY_STAGES, prescribed_recharge,
};
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, ThermalReduction,
};
use json::{interval_json, sourced_json};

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
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

fn range(lo: &str, hi: &str) -> Result<RationalInterval> {
    RationalInterval::new(lo.parse()?, hi.parse()?)
}
fn illustrative(lo: &str, hi: &str, source: &str) -> Result<QuantityInput> {
    QuantityInput::illustrative(range(lo, hi)?, source)
}

struct StageInput {
    name: String,
    duration: QuantityInput,
    temperature: QuantityInput,
    rate: QuantityInput,
}

fn stage_input(values: &[String]) -> Result<StageInput> {
    let stage = StageInput {
        name: values[0].clone(),
        duration: illustrative(&values[1], &values[1], &values[6])?,
        temperature: illustrative(&values[2], &values[3], &values[6])?,
        rate: illustrative(&values[4], &values[5], &values[6])?,
    };
    // A stage at 22 is 22 °C, not a temperature to measure the population at.
    super::in_kelvin("--stage", stage.temperature.bounds())?;
    Ok(stage)
}

fn thermal() -> Result<ThermalReduction> {
    ThermalReduction::new(
        DrivingTemperature::Core,
        range("290", "300")?,
        range("0", "30000")?,
        illustrative("0.001", "0.002", "synthetic small latent-feedback ratio")?,
        illustrative(
            "0.001",
            "0.002",
            "synthetic fast relaxation at each prescribed boundary",
        )?,
        "0.01".parse()?,
        "0.01".parse()?,
        "illustrative prescribed core-temperature reduction, including all stage transitions; no empirical authority",
    )
}

fn hazard(stage: &StageInput, surface: bool) -> Result<HazardCard> {
    let zero = illustrative("0", "0", "synthetic absent hazard contribution")?;
    let (volume, surface) = if surface {
        (zero.clone(), stage.rate.clone())
    } else {
        (stage.rate.clone(), zero.clone())
    };
    HazardCard::new(
        "0.000005".parse()?,
        volume,
        surface,
        zero,
        stage.temperature.bounds(),
        range("0.000001", "0.000005")?,
    )
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let mut cursor = 0;
    let mut stages = Vec::new();
    let mut surface = None;
    let mut growth = None;
    let mut stage_growth = BTreeMap::new();
    let mut capacity = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--stage" => {
                if stages.len() == MAX_HISTORY_STAGES {
                    return Err(invalid(format!(
                        "at most {MAX_HISTORY_STAGES} history stages are supported"
                    )));
                }
                stages.push(stage_input(take(arguments, &mut cursor, 7, flag)?)?);
            }
            "--stage-growth" => {
                let fields = take(arguments, &mut cursor, 4, flag)?;
                let duration = illustrative(&fields[1], &fields[2], &fields[3])?;
                if stage_growth.insert(fields[0].clone(), duration).is_some() {
                    return Err(invalid("duplicate stage growth duration"));
                }
            }
            "--surface" => set_once(&mut surface, true, flag)?,
            "--instantaneous" => set_once(&mut growth, GrowthLaw::Instantaneous, "growth law")?,
            "--growth-seconds" => {
                let values = take(arguments, &mut cursor, 3, flag)?;
                set_once(
                    &mut growth,
                    GrowthLaw::Linear {
                        duration_s: illustrative(&values[0], &values[1], &values[2])?,
                        valid_temperature_k: range("290", "300")?,
                    },
                    "growth law",
                )?;
            }
            "--latent-capacity-j" => {
                let values = take(arguments, &mut cursor, 3, flag)?;
                set_once(
                    &mut capacity,
                    illustrative(&values[0], &values[1], &values[2])?,
                    flag,
                )?;
            }
            _ => {
                return Err(invalid(format!(
                    "unknown history option {flag:?}; use --help"
                )));
            }
        }
    }
    if stages.is_empty() {
        for values in [
            [
                "warm",
                "60",
                "296",
                "296",
                "1/120",
                "1/120",
                "synthetic warm-stage temperature, timing and reference hazard",
            ],
            [
                "cool",
                "60",
                "294",
                "294",
                "1/30",
                "1/30",
                "synthetic cool-stage temperature, timing and reference hazard",
            ],
        ] {
            stages.push(stage_input(&values.map(str::to_owned))?);
        }
    }
    let growth = match growth {
        Some(law) => law,
        None => GrowthLaw::Linear {
            duration_s: illustrative(
                "90",
                "90",
                "synthetic fixed growth duration across the entire history",
            )?,
            valid_temperature_k: range("290", "300")?,
        },
    };
    let surface = surface.unwrap_or(false);
    let mut classes = Vec::new();
    for (name, radius) in [("large", "0.000005"), ("small", "0.000001")] {
        classes.push(CapsuleClass::new(
            name, "1/2".parse()?, illustrative(radius, radius, "synthetic fixed spherical size class")?,
            "same core and shell; no nucleant; cycle_index=0; initially fully remelted; no later remelt",
            hazard(&stages[0], surface)?, growth.clone(),
        )?);
    }
    let population = CapsulePopulation::new(classes, thermal()?)?;
    let mut history = Vec::with_capacity(stages.len());
    for stage in &stages {
        let hazard = hazard(stage, surface)?;
        let kinetics = match stage_growth.remove(&stage.name) {
            Some(duration) => HistoryKinetics::with_stage_linear_growth(
                hazard,
                duration,
                stage.temperature.bounds(),
            )?,
            None => HistoryKinetics::new(hazard, growth.clone()),
        };
        history.push(HistorySegment::new(
            stage.name.clone(),
            stage.temperature.clone(),
            stage.duration.clone(),
            thermal()?,
            population
                .classes()
                .iter()
                .map(|class| (class.name().to_owned(), kinetics.clone()))
                .collect(),
        )?);
    }
    if !stage_growth.is_empty() {
        return Err(invalid("growth duration names an unknown history stage"));
    }
    let result = prescribed_recharge(&population, &history)?;
    let capacity = match capacity {
        Some(value) => value,
        None => illustrative(
            "1000",
            "1000",
            "synthetic initial population latent capacity",
        )?,
    };
    output_json(&result, &capacity)
}

fn growth_json(growth: &GrowthLaw) -> String {
    match growth {
        GrowthLaw::Instantaneous => r#"{"kind":"instantaneous"}"#.to_owned(),
        GrowthLaw::Linear {
            duration_s,
            valid_temperature_k,
        } => format!(
            r#"{{"kind":"linear","duration":{},"temperature_domain":{}}}"#,
            sourced_json(duration_s, "s"),
            quantity(*valid_temperature_k, "K"),
        ),
    }
}

fn hazard_json(hazard: &HazardCard) -> String {
    format!(
        r#"{{"reference_radius_m":{},"volume_rate":{},"surface_rate":{},"nucleant_rate":{},"temperature_domain":{},"radius_domain":{}}}"#,
        string(&hazard.reference_radius_m().to_string()),
        sourced_json(hazard.volume_at_reference_per_s(), "1/s"),
        sourced_json(hazard.surface_at_reference_per_s(), "1/s"),
        sourced_json(hazard.nucleant_per_s(), "1/s"),
        quantity(hazard.valid_temperature_k(), "K"),
        quantity(hazard.valid_radius_m(), "m"),
    )
}

fn thermal_json(thermal: &ThermalReduction) -> String {
    format!(
        r#"{{"driving_temperature":{},"temperature_domain":{},"cumulative_hold_domain":{},"feedback_ratio":{},"relaxation_ratio":{},"max_feedback_ratio":{},"max_relaxation_ratio":{},"declaration":{}}}"#,
        string(thermal.driving_temperature().as_str()),
        quantity(thermal.temperature_k(), "K"),
        quantity(thermal.hold_s(), "s"),
        sourced_json(thermal.feedback_ratio(), "1"),
        sourced_json(thermal.relaxation_ratio(), "1"),
        string(&thermal.max_feedback_ratio().to_string()),
        string(&thermal.max_relaxation_ratio().to_string()),
        string(thermal.declaration()),
    )
}

fn output_json(result: &HistoryRecharge, capacity: &QuantityInput) -> Result<String> {
    let population: Vec<_> = result.population().classes().iter().map(|class| format!(
        r#"{{"name":{},"latent_capacity_share":{},"radius":{},"state":{},"initial_hazard_card":{},"growth":{}}}"#,
        string(class.name()), string(&class.latent_share().to_string()), sourced_json(class.radius_m(), "m"),
        string(class.state()), hazard_json(class.hazard()), growth_json(class.growth()),
    )).collect();
    let mut stages = Vec::with_capacity(result.segments().len());
    for (stage, trace) in result.segments().iter().zip(result.traces()) {
        let cards: Vec<_> = stage
            .classes()
            .iter()
            .map(|(name, kinetics)| {
                format!(
                    r#"{{"name":{},"hazard_card":{},"growth":{}}}"#,
                    string(name),
                    hazard_json(kinetics.hazard()),
                    growth_json(kinetics.growth()),
                )
            })
            .collect();
        let classes: Vec<_> = trace.classes.iter().map(|class| format!(
            r#"{{"name":{},"hazard":{},"cumulative_hazard":{},"survival":{},"crystallized_fraction":{},"uncrystallized_fraction":{}}}"#,
            string(&class.name), quantity(class.hazard_per_s, "1/s"), quantity(class.cumulative_hazard, "1"),
            interval_json(class.survival, "1"), interval_json(class.crystallized_fraction, "1"),
            interval_json(class.uncrystallized_fraction, "1"),
        )).collect();
        let ledger = trace.latent_ledger(capacity.clone())?;
        stages.push(format!(
            concat!(
                r#"{{"label":{},"duration":{},"temperature":{},"thermal_reduction":{},"class_cards":[{}],"#,
                r#""trace":{{"elapsed_s":{},"classes":[{}],"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{},"#,
                r#""latent_ledger":{{"released":{},"unrecovered":{},"closure_residual":{}}}}}}}"#
            ),
            string(stage.label()), sourced_json(stage.duration_s(), "s"), sourced_json(stage.temperature_k(), "K"),
            thermal_json(stage.thermal()), cards.join(","), string(&trace.elapsed_s.to_string()), classes.join(","),
            interval_json(trace.recovered_fraction, "1"), interval_json(trace.uncrystallized_fraction, "1"),
            interval_json(trace.never_nucleated_fraction, "1"), interval_json(ledger.released_j, "J"),
            interval_json(ledger.unrecovered_j, "J"), interval_json(ledger.closure_residual_j, "J"),
        ));
    }
    let final_trace = result.final_trace();
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.recharge-history.v1","ok":true,"authority":"unadmitted","admitted":false,"model_status":"Estimated","grants":[],"#,
            r#""scope":"illustrative prescribed-history population diagnostic","physical_recharge_claim":"Indeterminate","#,
            r#""model":{{"assumptions":{},"numerical_method":"exact cumulative rational hazards; outward bounded-series attenuation; analytic carried-cohort growth convolution"}},"#,
            r#""population":[{}],"population_thermal_reduction":{},"initial_latent_capacity":{},"stages":[{}],"#,
            r#""final":{{"elapsed_s":{},"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{}}},"#,
            r#""heterogeneity":{{"quenched_mean":{},"annealed_mean":{},"cycle_correlation":"unidentified"}},"#,
            r#""capsule_state":{{"intact_shell_number_fraction":{},"intact_shell_core_mass_fraction":{},"retained_core_reservoirs":null,"integrity_status":"unidentified"}}}}"#
        ),
        strings([
            "one initial complete remelt; no remelting, leakage or class changes within the history",
            "per-stage source cards cover the full declared temperature support; no interpolation between cards",
            "fractional growth progress carries across stages at each explicitly declared growth rate",
            "prescribed core temperature including stage transitions; thermal feedback and relaxation are caller declarations",
            "all journey parameters are illustrative; real sourced populations use the typed library API",
            "latent bookkeeping excludes sensible heat and is not measured DSC agreement",
        ].into_iter()),
        population.join(","), thermal_json(result.population().thermal()), sourced_json(capacity, "J"), stages.join(","),
        string(&final_trace.elapsed_s.to_string()), interval_json(final_trace.recovered_fraction, "1"),
        interval_json(final_trace.uncrystallized_fraction, "1"), interval_json(final_trace.never_nucleated_fraction, "1"),
        interval_json(final_trace.recovered_fraction, "1"), interval_json(final_trace.recovered_fraction, "1"),
        quantity(result.intact_shell_identified_set(), "1"), quantity(result.intact_shell_identified_set(), "1"),
    ))
}

fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.recharge-history.help.v1","ok":true,"scope":"synthetic two-size prescribed history; all inputs remain illustrative","options":{},"defaults":{{"stages":["warm 60s at 296K, reference rate 1/120s","cool 60s at 294K, reference rate 1/30s"],"growth_s":"90","latent_capacity_j":"1000"}},"limits":{{"stages":64,"temperature_k":["290","300"],"cumulative_time_s":"30000"}},"notes":{}}}"#,
        strings([
            "--stage LABEL EXACT_SECONDS TEMP_LO_K TEMP_HI_K RATE_LO_PER_S RATE_HI_PER_S SOURCE (repeatable, chronological; replaces both defaults)",
            "--surface (use surface rather than volume reference-rate scaling)",
            "--growth-seconds LO HI SOURCE (default finite growth duration)",
            "--stage-growth LABEL SECONDS_LO SECONDS_HI SOURCE (override for one stage; carries existing nuclei)",
            "--instantaneous (alternative to finite growth)",
            "--latent-capacity-j LO HI SOURCE",
        ].into_iter()),
        strings([
            "Each supplied stage temperature interval explicitly declares that stage rate card's validity support.",
            "The library supports different sourced kinetics per population class; this journey shares each illustrative stage card.",
            "Class state, capacity and growing nuclei carry across stages. A stage is not a new remelt cycle.",
            "Thermal feedback, switches between finite and instantaneous growth, and uncertain stage durations are unsupported, never silently approximated.",
        ].into_iter()),
    )
}
