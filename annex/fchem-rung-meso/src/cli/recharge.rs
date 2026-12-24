//! Bounded, source-preserving isothermal capsule-population diagnostic.

pub use super::bound_pu;
use super::json;

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take};
use bound_pu::pu::quantity;
use bound_pu::{set_once, sourced};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, PopulationRecharge,
    ThermalReduction, isothermal_recharge,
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

fn range(values: &[String]) -> Result<RationalInterval> {
    RationalInterval::new(values[0].parse()?, values[1].parse()?)
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let mut cursor = 0;
    let mut classes = Vec::new();
    let mut reference_radius = None;
    let mut volume = None;
    let mut surface = None;
    let mut nucleant = None;
    let mut rate_temperature = None;
    let mut rate_radius = None;
    let mut driving = None;
    let mut thermal_temperature = None;
    let mut thermal_hold = None;
    let mut feedback = None;
    let mut relaxation = None;
    let mut limits = None;
    let mut temperature = None;
    let mut time = None;
    let mut growth = None;
    let mut capacity = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--class" => {
                let v = take(arguments, &mut cursor, 8, flag)?;
                let radius = sourced(&v[2..6])?;
                super::in_metres(flag, radius.bounds())?;
                classes.push((
                    v[0].clone(),
                    v[1].parse::<Rational>()?,
                    radius,
                    v[6].clone(),
                    v[7].parse::<u32>().map_err(|_| {
                        invalid(format!(
                            "the cycle number of --class must be a whole number, 0 or more, and not {:?}",
                            v[7]
                        ))
                    })?,
                ));
            }
            "--reference-radius-m" => {
                let radius = take(arguments, &mut cursor, 1, flag)?[0].parse::<Rational>()?;
                super::in_metres(flag, RationalInterval::new(radius, radius)?)?;
                set_once(&mut reference_radius, radius, flag)?;
            }
            "--rate-temperature-domain"
            | "--rate-radius-domain"
            | "--thermal-temperature-domain"
            | "--thermal-hold-domain" => {
                let target = match flag.as_str() {
                    "--rate-temperature-domain" => &mut rate_temperature,
                    "--rate-radius-domain" => &mut rate_radius,
                    "--thermal-temperature-domain" => &mut thermal_temperature,
                    _ => &mut thermal_hold,
                };
                let mut given = range(take(arguments, &mut cursor, 2, flag)?)?;
                if flag.ends_with("-temperature-domain") {
                    given = super::in_kelvin(flag, given)?;
                }
                if flag == "--rate-radius-domain" {
                    given = super::in_metres(flag, given)?;
                }
                set_once(target, given, flag)?;
            }
            "--volume-rate"
            | "--surface-rate"
            | "--nucleant-rate"
            | "--feedback-ratio"
            | "--relaxation-ratio"
            | "--temperature-k"
            | "--time-s"
            | "--latent-capacity-j" => {
                let target = match flag.as_str() {
                    "--volume-rate" => &mut volume,
                    "--surface-rate" => &mut surface,
                    "--nucleant-rate" => &mut nucleant,
                    "--feedback-ratio" => &mut feedback,
                    "--relaxation-ratio" => &mut relaxation,
                    "--temperature-k" => &mut temperature,
                    "--time-s" => &mut time,
                    _ => &mut capacity,
                };
                let given = sourced(take(arguments, &mut cursor, 4, flag)?)?;
                if flag == "--temperature-k" {
                    super::in_kelvin(flag, given.bounds())?;
                }
                set_once(target, given, flag)?;
            }
            "--driving-temperature" => {
                let v = take(arguments, &mut cursor, 1, flag)?;
                let value = match v[0].as_str() {
                    "furnace" => DrivingTemperature::Furnace,
                    "pan" => DrivingTemperature::Pan,
                    "matrix" => DrivingTemperature::Matrix,
                    "shell" => DrivingTemperature::Shell,
                    "core" => DrivingTemperature::Core,
                    _ => {
                        return Err(invalid(
                            "driving temperature must be furnace, pan, matrix, shell or core",
                        ));
                    }
                };
                set_once(&mut driving, value, flag)?;
            }
            "--thermal-limits" => {
                let v = take(arguments, &mut cursor, 3, flag)?;
                set_once(
                    &mut limits,
                    (
                        v[0].parse::<Rational>()?,
                        v[1].parse::<Rational>()?,
                        v[2].clone(),
                    ),
                    flag,
                )?;
            }
            "--growth" => {
                let kind = &take(arguments, &mut cursor, 1, flag)?[0];
                let value = match kind.as_str() {
                    "instantaneous" => GrowthLaw::Instantaneous,
                    "linear" => {
                        let v = take(arguments, &mut cursor, 6, "--growth linear")?;
                        GrowthLaw::Linear {
                            duration_s: sourced(&v[..4])?,
                            valid_temperature_k: super::in_kelvin(
                                "--growth linear",
                                range(&v[4..])?,
                            )?,
                        }
                    }
                    _ => {
                        return Err(invalid(
                            "growth must be instantaneous or linear LO HI ORIGIN SOURCE T_LO T_HI",
                        ));
                    }
                };
                set_once(&mut growth, value, flag)?;
            }
            _ => return Err(invalid(format!("unknown recharge option {flag:?}"))),
        }
    }
    let (max_feedback, max_relaxation, declaration) =
        limits.ok_or_else(|| missing("--thermal-limits"))?;
    let thermal = ThermalReduction::new(
        driving.ok_or_else(|| missing("--driving-temperature"))?,
        thermal_temperature.ok_or_else(|| missing("--thermal-temperature-domain"))?,
        thermal_hold.ok_or_else(|| missing("--thermal-hold-domain"))?,
        feedback.ok_or_else(|| missing("--feedback-ratio"))?,
        relaxation.ok_or_else(|| missing("--relaxation-ratio"))?,
        max_feedback,
        max_relaxation,
        declaration,
    )?;
    let hazard = HazardCard::new(
        reference_radius.ok_or_else(|| missing("--reference-radius-m"))?,
        volume.ok_or_else(|| missing("--volume-rate"))?,
        surface.ok_or_else(|| missing("--surface-rate"))?,
        nucleant.ok_or_else(|| missing("--nucleant-rate"))?,
        rate_temperature.ok_or_else(|| missing("--rate-temperature-domain"))?,
        rate_radius.ok_or_else(|| missing("--rate-radius-domain"))?,
    )?;
    let growth = growth.ok_or_else(|| missing("--growth"))?;
    let mut population_classes = Vec::new();
    for (name, share, radius, state, cycle) in classes {
        population_classes.push(CapsuleClass::new(
            name,
            share,
            radius,
            format!("{state}; cycle_index={cycle}; initially fully remelted"),
            hazard.clone(),
            growth.clone(),
        )?);
    }
    let population = CapsulePopulation::new(population_classes, thermal)?;
    let result = isothermal_recharge(
        &population,
        temperature.ok_or_else(|| missing("--temperature-k"))?,
        time.ok_or_else(|| missing("--time-s"))?,
    )?;
    output_json(&result, capacity)
}

fn output_json(result: &PopulationRecharge, capacity: Option<QuantityInput>) -> Result<String> {
    let thermal = result.population().thermal();
    let rows: Vec<_> = result.population().classes().iter().zip(result.classes()).map(|(class, output)| {
        let hazard = class.hazard();
        let growth = match class.growth() {
            GrowthLaw::Instantaneous => r#"{"kind":"instantaneous"}"#.to_owned(),
            GrowthLaw::Linear { duration_s, valid_temperature_k } => format!(r#"{{"kind":"linear","duration":{},"temperature_domain":{}}}"#, sourced_json(duration_s, "s"), quantity(*valid_temperature_k, "K")),
        };
        format!(concat!(
            r#"{{"name":{},"latent_capacity_share":{},"radius":{},"state":{},"#,
            r#""rate_card":{{"reference_radius_m":{},"volume_at_reference":{},"surface_at_reference":{},"nucleant":{},"temperature_domain":{},"radius_domain":{}}},"growth":{},"#,
            r#""hazard":{},"survival":{},"crystallized_fraction":{},"uncrystallized_fraction":{}}}"#
        ), string(class.name()), string(&class.latent_share().to_string()), sourced_json(class.radius_m(), "m"), string(class.state()),
        string(&hazard.reference_radius_m().to_string()), sourced_json(hazard.volume_at_reference_per_s(), "1/s"), sourced_json(hazard.surface_at_reference_per_s(), "1/s"), sourced_json(hazard.nucleant_per_s(), "1/s"),
        quantity(hazard.valid_temperature_k(), "K"), quantity(hazard.valid_radius_m(), "m"), growth,
        quantity(output.hazard_per_s, "1/s"), interval_json(output.survival, "1"), interval_json(output.crystallized_fraction, "1"), interval_json(output.uncrystallized_fraction, "1"))
    }).collect();
    let ledger = if let Some(capacity) = capacity {
        let ledger = result.latent_ledger(capacity)?;
        format!(
            r#"{{"initial_capacity":{},"released":{},"unrecovered":{},"closure_residual":{},"scope":"conditional latent bookkeeping; no sensible heat or DSC-observation residual"}}"#,
            sourced_json(&ledger.initial_capacity_j, "J"),
            interval_json(ledger.released_j, "J"),
            interval_json(ledger.unrecovered_j, "J"),
            interval_json(ledger.closure_residual_j, "J")
        )
    } else {
        "null".to_owned()
    };
    let assumptions = strings(
        [
            "isothermal prescribed driving temperature; full remelt at t=0",
            "fixed spherical classes; no shell rupture, leakage, remelting or phase-path inference",
            "rate bounds cover the complete queried temperature support",
            "latent-capacity shares are exact and sum to one; no discarded slow tail",
            "source declarations and thermal tolerances are not authenticated admission evidence",
            "one-cycle conditional means do not identify quenched versus annealed heterogeneity",
        ]
        .into_iter(),
    );
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.recharge.v1","ok":true,"authority":"unadmitted","model_status":"Estimated","grants":[],"admitted":false,"#,
            r#""scope":"conditional isothermal population diagnostic","physical_recharge_claim":"Indeterminate","model":{{"assumptions":{},"numerical_method":"outward intervals; bounded-series exponential attenuation; analytic nucleation-growth convolution"}},"#,
            r#""inputs":{{"temperature":{},"hold":{},"thermal_reduction":{{"driving_temperature":{},"temperature_domain":{},"hold_domain":{},"feedback_ratio":{},"relaxation_ratio":{},"max_feedback_ratio":{},"max_relaxation_ratio":{},"declaration":{}}}}},"#,
            r#""classes":[{}],"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{},"#,
            r#""heterogeneity":{{"quenched_mean":{},"annealed_mean":{},"cycle_correlation":"unidentified"}},"#,
            r#""capsule_state":{{"intact_shell_number_fraction":{},"intact_shell_core_mass_fraction":{},"retained_core_reservoirs":null,"crystallization":"per-class conditional fractions above","recoverable_latent":"conditional recovered_latent_fraction above","integrity_status":"unidentified"}},"latent_ledger":{}}}"#
        ),
        assumptions,
        sourced_json(result.temperature_k(), "K"),
        sourced_json(result.hold_s(), "s"),
        string(thermal.driving_temperature().as_str()),
        quantity(thermal.temperature_k(), "K"),
        quantity(thermal.hold_s(), "s"),
        sourced_json(thermal.feedback_ratio(), "1"),
        sourced_json(thermal.relaxation_ratio(), "1"),
        string(&thermal.max_feedback_ratio().to_string()),
        string(&thermal.max_relaxation_ratio().to_string()),
        string(thermal.declaration()),
        rows.join(","),
        interval_json(result.recovered_fraction(), "1"),
        interval_json(result.uncrystallized_fraction(), "1"),
        interval_json(result.never_nucleated_fraction(), "1"),
        interval_json(result.recovered_fraction(), "1"),
        interval_json(result.recovered_fraction(), "1"),
        quantity(result.intact_shell_identified_set(), "1"),
        quantity(result.intact_shell_identified_set(), "1"),
        ledger
    ))
}

fn help_json() -> String {
    let flags = strings([
        "--class NAME EXACT_LATENT_CAPACITY_SHARE RADIUS_LO RADIUS_HI ORIGIN SOURCE CORE_SHELL_NUCLEANT_STATE CYCLE_INDEX (repeatable)",
        "--reference-radius-m METERS",
        "--volume-rate LO HI ORIGIN SOURCE (1/s at reference radius)",
        "--surface-rate LO HI ORIGIN SOURCE (1/s at reference radius)",
        "--nucleant-rate LO HI ORIGIN SOURCE (1/s per capsule)",
        "--rate-temperature-domain LO HI (K)",
        "--rate-radius-domain LO HI (m)",
        "--growth instantaneous | --growth linear LO HI ORIGIN SOURCE T_LO T_HI (s and K)",
        "--driving-temperature furnace|pan|matrix|shell|core",
        "--thermal-temperature-domain LO HI (K)",
        "--thermal-hold-domain LO HI (s)",
        "--feedback-ratio LO HI ORIGIN SOURCE (adiabatic rise / hazard temperature scale)",
        "--relaxation-ratio LO HI ORIGIN SOURCE (maximum thermal / kinetic or forcing time)",
        "--thermal-limits MAX_FEEDBACK MAX_RELAXATION SOURCE",
        "--temperature-k LO HI ORIGIN SOURCE",
        "--time-s LO HI ORIGIN SOURCE",
        "--latent-capacity-j LO HI ORIGIN SOURCE (optional; declared population capacity)",
    ].into_iter());
    format!(
        r#"{{"schema":"fchem.recharge.help.v1","ok":true,"flags":{},"origins":["measurement","specification","illustrative"],"numbers":"exact integers, decimals or rationals","scope":"one shared rate/growth card across bounded classes; library API supports distinct cards","authority":"unadmitted"}}"#,
        flags
    )
}
