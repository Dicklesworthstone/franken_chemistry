#![forbid(unsafe_code)]

//! Explicit mobile-bin inventories and selected perfect-sink transport models.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
mod bound_pu;
#[allow(dead_code)]
#[path = "../../support/migration.rs"]
mod migration_input;

use bound_pu::design::{self, CliOutcome, missing, string, strings, take};
use bound_pu::pu::quantity;
use bound_pu::set_once;
use fchem_elements::{Rational, Result};
use fchem_rung_meso::migration::{
    AccumulationResult, FixedDomain, SinkExperiment, SinkModel, accumulate, point_accumulation,
};
use migration_input::{
    InventoryArgs, bin_json, bounds, face, face_text, interval, invalid, rational,
};
use std::process::ExitCode;

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

/// Help, success and typed refusals are each one JSON record.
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
    let mut inventory_args = InventoryArgs::default();
    let mut area = None;
    let mut thickness = None;
    let mut temperature = None;
    let mut time = None;
    let mut state = None;
    let mut sink_face = None;
    let mut max_fourier = None;
    let mut model = None;
    let mut fixed_domain = None;
    let mut experiment_source = None;
    let mut point = false;
    let mut cursor = 0;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        if inventory_args.consume(flag, arguments, &mut cursor)? {
            continue;
        }
        match flag.as_str() {
            "--model" => {
                let value = &take(arguments, &mut cursor, 1, flag)?[0];
                if !matches!(value.as_str(), "early-time" | "finite-slab") {
                    return Err(invalid("--model must be early-time or finite-slab"));
                }
                set_once(&mut model, value.clone(), flag)?;
            }
            "--point" => {
                if point {
                    return Err(invalid("--point may occur only once"));
                }
                point = true;
            }
            "--area-m2"
            | "--thickness-m"
            | "--temperature-k"
            | "--time-s"
            | "--max-fourier-number" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].parse::<Rational>()?;
                let target = match flag.as_str() {
                    "--area-m2" => &mut area,
                    "--thickness-m" => &mut thickness,
                    "--temperature-k" => &mut temperature,
                    "--time-s" => &mut time,
                    _ => &mut max_fourier,
                };
                set_once(target, value, flag)?;
            }
            "--experiment-source" | "--state" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].clone();
                let target = if flag == "--state" {
                    &mut state
                } else {
                    &mut experiment_source
                };
                set_once(target, value, flag)?;
            }
            "--face" => set_once(
                &mut sink_face,
                face(&take(arguments, &mut cursor, 1, flag)?[0])?,
                flag,
            )?,
            "--fixed-domain" => {
                let values = take(arguments, &mut cursor, 5, flag)?;
                set_once(
                    &mut fixed_domain,
                    FixedDomain::new(
                        values[0].parse()?,
                        bounds(&values[1..3])?,
                        values[3].parse()?,
                        values[4].clone(),
                    )?,
                    flag,
                )?;
            }
            _ => return Err(invalid(format!("unknown migration option {flag:?}"))),
        }
    }
    let inventory = inventory_args.finish()?;
    let model = match model.as_deref().unwrap_or("early-time") {
        "finite-slab" => {
            if max_fourier.is_some() {
                return Err(invalid(
                    "--max-fourier-number applies only to --model early-time; finite-slab resolves depletion without a short-time cutoff",
                ));
            }
            SinkModel::FiniteSlab
        }
        _ => SinkModel::EarlyTime {
            max_fourier_number: max_fourier.ok_or_else(|| missing("--max-fourier-number"))?,
        },
    };
    let experiment = SinkExperiment::with_model(
        area.ok_or_else(|| missing("--area-m2"))?,
        thickness.ok_or_else(|| missing("--thickness-m"))?,
        temperature.ok_or_else(|| missing("--temperature-k"))?,
        state.ok_or_else(|| missing("--state"))?,
        sink_face.ok_or_else(|| missing("--face"))?,
        model,
        fixed_domain.ok_or_else(|| missing("--fixed-domain"))?,
        experiment_source.ok_or_else(|| missing("--experiment-source"))?,
    )?;
    let time = time.ok_or_else(|| missing("--time-s"))?;
    let result = if point {
        point_accumulation(&inventory, &experiment, time)?
    } else {
        accumulate(&inventory, &experiment, time)?
    };
    result_json(arguments, &result, point)
}

fn result_json(arguments: &[String], result: &AccumulationResult, point: bool) -> Result<String> {
    let inventory = result.inventory();
    let experiment = result.experiment();
    let domain = experiment.kinematics();
    let bins = inventory
        .species()
        .iter()
        .map(bin_json)
        .collect::<Vec<_>>()
        .join(",");
    let rows = result
        .species()
        .iter()
        .map(|row| {
            format!(
                concat!(
                    r#"{{"id":{},"initial_mass":{},"fraction_transferred":{},"transferred_mass":{},"#,
                    r#""bulk_mass":{},"accumulation_kg_m2":{},"fourier_number":{}}}"#
                ),
                string(row.id()),
                quantity(row.initial_mass_kg(), "kg"),
                interval(row.fraction_transferred(), "1"),
                interval(row.transferred_mass_kg(), "kg"),
                interval(row.bulk_mass_kg(), "kg"),
                interval(row.accumulation_kg_m2(), "kg/m^2"),
                interval(row.fourier_number(), "1"),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let assay = result
        .assay_recommendation()
        .map(string)
        .unwrap_or_else(|| "null".to_owned());
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.migration.v1","ok":true,"operation":{},"model_status":"Estimated","#,
            r#""authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""model":{{"kind":{},"law":{},"#,
            r#""inventory_domain":"declared per-bin mass boxes with a shared chemical-sol mass constraint; independent additives and initial external bins","#,
            r#""assumptions":{},"early_time_validity":{},"numerical_method":{},"#,
            r#""kinematics":"fixed domain with no advection; swelling error is reported separately; no moving-domain evolution","#,
            r#""product_prediction":false,"tack_verdict":false,"source_documents_verified":false}},"#,
            r#""inputs":{{"arguments":{},"film_mass":{},"declared_chemical_sol_mass":{},"feasible_chemical_sol_mass":{},"chemical_sol_fraction":{},"inventory_source":{},"bins":[{}],"#,
            r#""experiment":{{"area":{},"thickness":{},"temperature":{},"state":{},"face":{},"time":{},"max_fourier_number":{},"source":{}}},"#,
            r#""fixed_domain":{{"initial_j":{},"j_support":{},"max_relative_strain":{},"source":{}}}}},"#,
            r#""result":{{"underidentified":{},"species":[{}],"transferred_mass":{},"bulk_mass":{},"accumulation_kg_m2":{},"max_fourier_number":{},"kinematic_relative_error_bound":{},"assay_recommendation":{}}}}}"#
        ),
        string(if point { "point-accumulation" } else { "extremal-accumulation" }),
        string(experiment.model().name()),
        string(experiment.model().law()),
        strings([
            "initially uniform concentrations",
            "one perfect absorbing face and the opposite face sealed; other reservoirs are inactive",
            "constant positive or zero mutual diffusivities over each declared T/c/state support",
            "nonreacting mass bins; no stoichiometric conversion",
            "no partitioning, evaporation, adsorption or external influx during this diagnostic",
            "chemical sol is a model constraint, not a measured extractables fraction",
            "marginal result intervals share inputs and must not be recombined as independent observations",
        ].into_iter()),
        experiment.max_fourier_number().map(|_| string("declared maximum Fourier number; no certified finite-slab truncation error")).unwrap_or_else(|| "null".into()),
        string(match experiment.model() {
            SinkModel::EarlyTime { .. } => "outward arithmetic on the semi-infinite approximation",
            SinkModel::FiniteSlab => "outward finite-slab eigenfunction series and small-time image bounds, with omitted tails enclosed",
        }),
        strings(arguments.iter().map(String::as_str)),
        rational(inventory.film_mass_kg(), "kg"),
        quantity(inventory.declared_chemical_sol_mass_kg(), "kg"),
        quantity(inventory.chemical_sol_mass_kg(), "kg"),
        quantity(inventory.chemical_sol_fraction()?, "1"),
        string(inventory.source()),
        bins,
        rational(experiment.area_m2(), "m^2"),
        rational(experiment.thickness_m(), "m"),
        rational(experiment.temperature_k(), "K"),
        string(experiment.state()),
        string(face_text(experiment.face())),
        rational(result.time_s(), "s"),
        experiment.max_fourier_number().map(|value| rational(value, "1")).unwrap_or_else(|| "null".into()),
        string(experiment.source()),
        rational(domain.initial_j(), "1"),
        quantity(domain.j_support(), "1"),
        rational(domain.max_relative_strain(), "1"),
        string(domain.source()),
        result.is_underidentified(),
        rows,
        interval(result.transferred_mass_kg(), "kg"),
        interval(result.bulk_mass_kg(), "kg"),
        interval(result.accumulation_kg_m2(), "kg/m^2"),
        interval(result.max_fourier_number(), "1"),
        rational(result.kinematic_relative_error_bound(), "1"),
        assay,
    ))
}

fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.migration.help.v1","ok":true,"usage":{},"notes":{}}}"#,
        strings([
            "--film-mass-kg MASS --chemical-sol-mass-kg LOW HIGH --inventory-source SOURCE",
            "--area-m2 AREA --thickness-m LENGTH --temperature-k T --time-s TIME --state STATE --face top|substrate",
            "--model early-time|finite-slab (default early-time); --max-fourier-number MAX (required only for early-time)",
            "--fixed-domain INITIAL_J J_LOW J_HIGH MAX_RELATIVE_STRAIN SOURCE --experiment-source SOURCE",
            "--diffusion-semantics KIND FRAME BASIS",
            "--bin ID ORIGIN MASS_LOW MASS_HIGH D_LOW D_HIGH INPUT_KIND D_SOURCE (repeat per bin)",
            "--bin-support ID T_LOW T_HIGH C_LOW C_HIGH STATE SOURCE (required per bin)",
            "--bin-assumption ID BIN_ASSUMPTION NONREACTING_SOURCE (required per bin)",
            "--point (optional; refuses an underidentified inventory)",
        ].into_iter()),
        strings([
            "Numbers are exact rational strings; diffusivity is m^2/s, concentration kg/m^3, mass kg, time s, temperature K.",
            "The supported diffusion semantics are fick-mutual polymer mass-per-current-volume; raw self-tracer, other frames and other bases refuse.",
            "INPUT_KIND is specification, measurement or illustrative; source declarations are not independently verified.",
            "ORIGIN is chemical-sol, additive, external-top or external-substrate; external bins are already in the initial bulk, with their intake face retained.",
            "No bin is inferred from a scalar sol fraction. Every bin needs an explicit chemistry/fragment mapping assumption and nonreacting premise.",
            "Uncertain chemical-sol bin masses are coupled by the declared total. The default returns extremal bounds and an assay recommendation.",
            "The early-time and fixed-domain limits are explicit model premises, not a finite-film product validation.",
            "Finite-slab resolves one-face release through depletion with the opposite face sealed; its numerical tail is enclosed, but no empirical model discrepancy or physical admission is supplied.",
        ].into_iter()),
    )
}
