#![forbid(unsafe_code)]

//! Explicit mobile-bin inventories and the early-time perfect-sink diagnostic.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
mod bound_pu;

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, missing, string, strings, take};
use bound_pu::pu::{origin, quantity};
use bound_pu::{set_once, sourced};
use fchem_claim::slot::{
    AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame, SlotSemantics,
};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::{
    AccumulationResult, ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies,
    MobileSpeciesInventory, SinkExperiment, accumulate, point_accumulation,
};
use fs_ivl::Interval;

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

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply explicit nonreacting bins, their mass supports and sourced diffusion declarations; use --help for the input schema.",
    )
}

#[derive(Clone)]
struct Bin {
    origin: MobileOrigin,
    mass_kg: RationalInterval,
    diffusion: QuantityInput,
}

struct Support {
    temperature_k: RationalInterval,
    concentration_kg_m3: RationalInterval,
    state: String,
    source: String,
}

fn insert<T>(map: &mut BTreeMap<String, T>, id: &str, value: T, option: &str) -> Result<()> {
    if map.insert(id.to_owned(), value).is_some() {
        return Err(invalid(format!("{option} repeats bin {id:?}")));
    }
    Ok(())
}

fn bounds(values: &[String]) -> Result<RationalInterval> {
    RationalInterval::new(values[0].parse()?, values[1].parse()?)
}

fn face(value: &str) -> Result<Face> {
    match value {
        "top" => Ok(Face::Top),
        "substrate" => Ok(Face::Substrate),
        _ => Err(invalid("face must be top or substrate")),
    }
}

fn mobile_origin(value: &str) -> Result<MobileOrigin> {
    match value {
        "chemical-sol" => Ok(MobileOrigin::ChemicalSol),
        "additive" => Ok(MobileOrigin::Additive),
        "external-top" => Ok(MobileOrigin::External { face: Face::Top }),
        "external-substrate" => Ok(MobileOrigin::External {
            face: Face::Substrate,
        }),
        "external" => MobileOrigin::external(None),
        _ => Err(invalid(
            "bin origin must be chemical-sol, additive, external-top or external-substrate",
        )),
    }
}

fn diffusion_spec(values: &[String]) -> Result<DiffusionSpec> {
    let kind = match values[0].as_str() {
        "self-tracer" => DiffusionKind::SelfTracer,
        "maxwell-stefan" => DiffusionKind::MaxwellStefan,
        "onsager" => DiffusionKind::Onsager,
        "fick-mutual" => DiffusionKind::FickMutual,
        _ => return Err(invalid("unknown diffusion kind")),
    };
    let frame = match values[1].as_str() {
        "volume" => FluxFrame::Volume,
        "mass" => FluxFrame::Mass,
        "molar" => FluxFrame::Molar,
        "polymer" => FluxFrame::Polymer,
        _ => return Err(invalid("unknown diffusion flux frame")),
    };
    let basis = match values[2].as_str() {
        "mass-per-current-volume" => ConcentrationBasis::MassPerCurrentVolume,
        "mass-fraction" => ConcentrationBasis::MassFraction,
        "volume-fraction" => ConcentrationBasis::VolumeFraction,
        _ => return Err(invalid("unknown diffusion concentration basis")),
    };
    let axes = ["T", "c", "state"]
        .into_iter()
        .map(|axis| AxisId::new(axis).expect("fixed valid diffusion axis"))
        .collect();
    DiffusionSpec::new(kind, frame, basis, axes).map_err(|error| {
        Refusal::new(
            RefusalCode::DiffusionKind,
            error.reason,
            "Declare diffusion kind, frame, concentration basis and support over T, c and state.",
        )
    })
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let mut film_mass = None;
    let mut chemical_sol = None;
    let mut inventory_source = None;
    let mut area = None;
    let mut thickness = None;
    let mut temperature = None;
    let mut time = None;
    let mut state = None;
    let mut sink_face = None;
    let mut max_fourier = None;
    let mut fixed_domain = None;
    let mut experiment_source = None;
    let mut semantics = None;
    let mut point = false;
    let mut bins = BTreeMap::new();
    let mut supports = BTreeMap::new();
    let mut assumptions = BTreeMap::new();
    let mut cursor = 0;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--point" => {
                if point {
                    return Err(invalid("--point may occur only once"));
                }
                point = true;
            }
            "--film-mass-kg"
            | "--area-m2"
            | "--thickness-m"
            | "--temperature-k"
            | "--time-s"
            | "--max-fourier-number" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].parse::<Rational>()?;
                let target = match flag.as_str() {
                    "--film-mass-kg" => &mut film_mass,
                    "--area-m2" => &mut area,
                    "--thickness-m" => &mut thickness,
                    "--temperature-k" => &mut temperature,
                    "--time-s" => &mut time,
                    _ => &mut max_fourier,
                };
                set_once(target, value, flag)?;
            }
            "--inventory-source" | "--experiment-source" | "--state" => {
                let value = take(arguments, &mut cursor, 1, flag)?[0].clone();
                let target = match flag.as_str() {
                    "--inventory-source" => &mut inventory_source,
                    "--experiment-source" => &mut experiment_source,
                    _ => &mut state,
                };
                set_once(target, value, flag)?;
            }
            "--chemical-sol-mass-kg" => {
                set_once(
                    &mut chemical_sol,
                    bounds(take(arguments, &mut cursor, 2, flag)?)?,
                    flag,
                )?;
            }
            "--face" => {
                set_once(
                    &mut sink_face,
                    face(&take(arguments, &mut cursor, 1, flag)?[0])?,
                    flag,
                )?;
            }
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
            "--diffusion-semantics" => {
                set_once(
                    &mut semantics,
                    diffusion_spec(take(arguments, &mut cursor, 3, flag)?)?,
                    flag,
                )?;
            }
            "--bin" => {
                let values = take(arguments, &mut cursor, 8, flag)?;
                insert(
                    &mut bins,
                    &values[0],
                    Bin {
                        origin: mobile_origin(&values[1])?,
                        mass_kg: bounds(&values[2..4])?,
                        diffusion: sourced(&values[4..8])?,
                    },
                    flag,
                )?;
            }
            "--bin-support" => {
                let values = take(arguments, &mut cursor, 7, flag)?;
                insert(
                    &mut supports,
                    &values[0],
                    Support {
                        temperature_k: bounds(&values[1..3])?,
                        concentration_kg_m3: bounds(&values[3..5])?,
                        state: values[5].clone(),
                        source: values[6].clone(),
                    },
                    flag,
                )?;
            }
            "--bin-assumption" => {
                let values = take(arguments, &mut cursor, 3, flag)?;
                insert(
                    &mut assumptions,
                    &values[0],
                    (values[1].clone(), values[2].clone()),
                    flag,
                )?;
            }
            _ => return Err(invalid(format!("unknown migration option {flag:?}"))),
        }
    }
    for id in supports.keys().chain(assumptions.keys()) {
        if !bins.contains_key(id) {
            return Err(invalid(format!("declaration refers to unknown bin {id:?}")));
        }
    }
    let mut species = Vec::with_capacity(bins.len());
    for (id, bin) in bins {
        let support = supports
            .remove(&id)
            .ok_or_else(|| missing(&format!("--bin-support for {id:?}")))?;
        let (assumption, nonreacting_source) = assumptions
            .remove(&id)
            .ok_or_else(|| missing(&format!("--bin-assumption for {id:?}")))?;
        let diffusion = ConstantDiffusion::new(
            semantics
                .as_ref()
                .ok_or_else(|| missing("--diffusion-semantics"))?
                .clone(),
            bin.diffusion,
            support.temperature_k,
            support.concentration_kg_m3,
            support.state,
            support.source,
        )?;
        species.push(MobileSpecies::new(
            id,
            bin.origin,
            bin.mass_kg,
            diffusion,
            assumption,
            nonreacting_source,
        )?);
    }
    let inventory = MobileSpeciesInventory::new(
        film_mass.ok_or_else(|| missing("--film-mass-kg"))?,
        chemical_sol.ok_or_else(|| missing("--chemical-sol-mass-kg"))?,
        species,
        inventory_source.ok_or_else(|| missing("--inventory-source"))?,
    )?;
    let experiment = SinkExperiment::new(
        area.ok_or_else(|| missing("--area-m2"))?,
        thickness.ok_or_else(|| missing("--thickness-m"))?,
        temperature.ok_or_else(|| missing("--temperature-k"))?,
        state.ok_or_else(|| missing("--state"))?,
        sink_face.ok_or_else(|| missing("--face"))?,
        max_fourier.ok_or_else(|| missing("--max-fourier-number"))?,
        fixed_domain.ok_or_else(|| missing("--fixed-domain"))?,
        experiment_source.ok_or_else(|| missing("--experiment-source"))?,
    )?;
    let time = time.ok_or_else(|| missing("--time-s"))?;
    let result = if point {
        point_accumulation(&inventory, &experiment, time)?
    } else {
        accumulate(&inventory, &experiment, time)?
    };
    Ok(result_json(arguments, &result, point)?)
}

fn rational(value: Rational, unit: &str) -> String {
    quantity(RationalInterval::point(value), unit)
}

fn interval(value: Interval, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        value.lo(),
        value.hi(),
        string(unit),
    )
}

fn source_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

fn face_text(face: Face) -> &'static str {
    match face {
        Face::Top => "top",
        Face::Substrate => "substrate",
    }
}

fn bin_json(bin: &MobileSpecies) -> String {
    let origin = match bin.origin() {
        MobileOrigin::ChemicalSol => r#"{"kind":"chemical-sol"}"#.to_owned(),
        MobileOrigin::Additive => r#"{"kind":"additive"}"#.to_owned(),
        MobileOrigin::External { face } => format!(
            r#"{{"kind":"external","initial_reservoir":"bulk","declared_intake_face":{}}}"#,
            string(face_text(face)),
        ),
    };
    let diffusion = bin.diffusion();
    format!(
        concat!(
            r#"{{"id":{},"origin":{},"declared_bulk_mass":{},"feasible_bulk_mass":{},"#,
            r#""bin_assumption":{},"nonreacting_source":{},"diffusion":{{"semantics":{},"value":{},"#,
            r#""valid_temperature":{},"valid_concentration":{},"state":{},"support_source":{}}}}}"#
        ),
        string(bin.id()),
        origin,
        quantity(bin.declared_bulk_mass_kg(), "kg"),
        quantity(bin.bulk_mass_kg(), "kg"),
        string(bin.bin_assumption()),
        string(bin.nonreacting_source()),
        string(&SlotSemantics::Diffusion(diffusion.spec().clone()).to_text()),
        source_json(diffusion.d_m2_s(), "m^2/s"),
        quantity(diffusion.valid_temperature_k(), "K"),
        quantity(diffusion.valid_concentration_kg_m3(), "kg/m^3"),
        string(diffusion.state()),
        string(diffusion.source()),
    )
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
            r#""model":{{"law":"early-time perfect sink: M_i/A = 2 c_i0 sqrt(D_i t / pi)","#,
            r#""inventory_domain":"declared per-bin mass boxes with a shared chemical-sol mass constraint; independent additives and initial external bins","#,
            r#""assumptions":{},"early_time_validity":"declared maximum Fourier number; no certified finite-slab truncation error","#,
            r#""kinematics":"fixed domain with no advection; swelling error is reported separately; no moving-domain evolution","#,
            r#""product_prediction":false,"tack_verdict":false,"source_documents_verified":false}},"#,
            r#""inputs":{{"arguments":{},"film_mass":{},"declared_chemical_sol_mass":{},"feasible_chemical_sol_mass":{},"chemical_sol_fraction":{},"inventory_source":{},"bins":[{}],"#,
            r#""experiment":{{"area":{},"thickness":{},"temperature":{},"state":{},"face":{},"time":{},"max_fourier_number":{},"source":{}}},"#,
            r#""fixed_domain":{{"initial_j":{},"j_support":{},"max_relative_strain":{},"source":{}}}}},"#,
            r#""result":{{"underidentified":{},"species":[{}],"transferred_mass":{},"bulk_mass":{},"accumulation_kg_m2":{},"max_fourier_number":{},"kinematic_relative_error_bound":{},"assay_recommendation":{}}}}}"#
        ),
        string(if point { "point-accumulation" } else { "extremal-accumulation" }),
        strings([
            "initially uniform concentrations",
            "one perfect absorbing face; other reservoirs are inactive",
            "constant positive or zero mutual diffusivities over each declared T/c/state support",
            "nonreacting mass bins; no stoichiometric conversion",
            "no partitioning, evaporation, adsorption or external influx during this diagnostic",
            "chemical sol is a model constraint, not a measured extractables fraction",
            "marginal result intervals share inputs and must not be recombined as independent observations",
        ].into_iter()),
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
        rational(experiment.max_fourier_number(), "1"),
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
            "--max-fourier-number MAX --fixed-domain INITIAL_J J_LOW J_HIGH MAX_RELATIVE_STRAIN SOURCE --experiment-source SOURCE",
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
        ].into_iter()),
    )
}
