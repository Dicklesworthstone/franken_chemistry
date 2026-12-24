//! Recharge of a capsule population that warms the specimen while it solidifies.
//!
//! The surroundings keep their temperature. `finite_bath_recharge` reads the same population and lets them warm up.
use super::bound_pu;
use crate::pcm_coupled::{
    CommonTemperatureBody, CoupledBathStage, CoupledClass, CoupledControls, CoupledPopulation,
    CoupledRecharge, CoupledTrace, ExponentialGrowthClock, ExponentialTemperatureHazard,
    coupled_recharge,
};
use crate::pcm_population::{CapsuleClass, GrowthLaw, HazardCard};
use bound_pu::design::{self, CliOutcome, invalid, missing, string, take};
use bound_pu::{set_once, sourced};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};
use std::collections::BTreeMap;
use std::process::ExitCode;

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
/// A sourced temperature that `flag` gave. One that is most likely in °C is refused.
pub(super) fn kelvin(flag: &str, values: &[String]) -> Result<QuantityInput> {
    let given = sourced(values)?;
    super::in_kelvin(flag, given.bounds())?;
    Ok(given)
}
fn unique<T>(map: &mut BTreeMap<String, T>, name: &str, value: T, flag: &str) -> Result<()> {
    if map.insert(name.to_owned(), value).is_some() {
        return Err(invalid(format!("{flag} repeats class {name:?}")));
    }
    Ok(())
}
fn receiver_first(flag: &str) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        format!("{flag} belongs to a receiver that warms up, whose options come first"),
        "Begin with --bath-capacity-j-k, --bath-initial-temperature-k, --bath-temperature-domain, --bath-assumption and every --contact-stage. Then write --population and the other options, without --stage.",
    )
}
struct ClassInput {
    share: Rational,
    radius: QuantityInput,
    state: String,
}
struct HazardInput {
    reference_radius: Rational,
    reference_temperature: QuantityInput,
    theta: QuantityInput,
    temperature_domain: RationalInterval,
    radius_domain: RationalInterval,
    assumption: String,
}
struct GrowthInput {
    law: GrowthLaw,
    declaration: String,
}
/// Parsed authored population and history, before numerical integration.
/// The population retains every quantity source; explicit instantaneous-growth
/// declarations live here because that enum variant has no source field.
#[derive(Debug, Clone)]
pub struct PreparedCoupled {
    pub population: CoupledPopulation,
    pub stages: Vec<CoupledBathStage>,
    pub controls: CoupledControls,
    pub growth_declarations: BTreeMap<String, String>,
}
fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let prepared = prepare(arguments)?;
    let result = coupled_recharge(&prepared.population, &prepared.stages, prepared.controls)?;
    let report = report(&result, &prepared.growth_declarations);
    Ok(format!(
        r#"{{"schema":"fchem.coupled-recharge.v1","ok":true,{}"#,
        &report[1..]
    ))
}
/// Parse a fully authored diagnostic without running the coupled solver.
pub fn prepare(arguments: &[String]) -> Result<PreparedCoupled> {
    prepare_input(arguments, None)
}
/// Compose separately established specimen crystallization energy and sensible
/// capacity with the same authored population/history grammar. The caller must
/// establish those quantities' physical basis; this parser does not infer a
/// crystallization exotherm from a melting card. Shadow CLI values are refused.
pub fn prepare_with_energy_and_capacity(
    arguments: &[String],
    crystallization: QuantityInput,
    capacity: QuantityInput,
) -> Result<PreparedCoupled> {
    prepare_input(arguments, Some((crystallization, capacity)))
}
fn prepare_input(
    arguments: &[String],
    specimen_inputs: Option<(QuantityInput, QuantityInput)>,
) -> Result<PreparedCoupled> {
    design::bounded_arguments(arguments)?;
    let specimen_inputs_bound = specimen_inputs.is_some();
    let (mut crystallization_energy, mut capacity) = match specimen_inputs {
        Some((energy, capacity)) => (Some(energy), Some(capacity)),
        None => (None, None),
    };
    let mut cursor = 0;
    let mut initial = None;
    let mut temperature_domain = None;
    let mut melting = None;
    let mut relaxation = None;
    let mut relaxation_limit = None;
    let mut thermal_assumption = None;
    let mut allocation = None;
    let mut controls = None;
    let mut initial_state = None;
    let mut growth = None;
    let mut class_growth = BTreeMap::new();
    let mut growth_clocks = BTreeMap::new();
    let mut classes = BTreeMap::new();
    let mut hazards = BTreeMap::new();
    let mut volume = BTreeMap::new();
    let mut surface = BTreeMap::new();
    let mut nucleant = BTreeMap::new();
    let mut stages = Vec::new();
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--heat-capacity-j-k"
            | "--initial-temperature-k"
            | "--melting-onset-k"
            | "--relaxation-ratio"
            | "--crystallization-energy-j" => {
                if specimen_inputs_bound
                    && matches!(
                        flag.as_str(),
                        "--heat-capacity-j-k" | "--crystallization-energy-j"
                    )
                {
                    return Err(invalid(format!(
                        "{flag} cannot override separately bound specimen energy or sensible capacity; remove the shadow input"
                    )));
                }
                let target = match flag.as_str() {
                    "--heat-capacity-j-k" => &mut capacity,
                    "--initial-temperature-k" => &mut initial,
                    "--melting-onset-k" => &mut melting,
                    "--relaxation-ratio" => &mut relaxation,
                    _ => &mut crystallization_energy,
                };
                let values = take(arguments, &mut cursor, 4, flag)?;
                let given = match flag.as_str() {
                    "--initial-temperature-k" | "--melting-onset-k" => kelvin(flag, values)?,
                    _ => sourced(values)?,
                };
                set_once(target, given, flag)?;
            }
            "--temperature-domain" => {
                set_once(
                    &mut temperature_domain,
                    super::in_kelvin(flag, range(take(arguments, &mut cursor, 2, flag)?)?)?,
                    flag,
                )?;
            }
            "--relaxation-limit" => {
                let values = take(arguments, &mut cursor, 1, flag)?;
                set_once(&mut relaxation_limit, values[0].parse::<Rational>()?, flag)?;
            }
            "--thermal-assumption" | "--energy-allocation" | "--initial-state" | "--growth" => {
                let target = match flag.as_str() {
                    "--thermal-assumption" => &mut thermal_assumption,
                    "--energy-allocation" => &mut allocation,
                    "--initial-state" => &mut initial_state,
                    _ => &mut growth,
                };
                set_once(
                    target,
                    take(arguments, &mut cursor, 1, flag)?[0].clone(),
                    flag,
                )?;
            }
            "--controls" => {
                let values = take(arguments, &mut cursor, 6, flag)?;
                let unread = |index: usize| {
                    invalid(format!("--controls: {:?} is not a number", values[index]))
                };
                let n = |index: usize| values[index].parse::<f64>().map_err(|_| unread(index));
                let value = CoupledControls {
                    maximum_step_s: n(0)?,
                    minimum_step_s: n(1)?,
                    temperature_tolerance_k: n(2)?,
                    fraction_tolerance: n(3)?,
                    energy_tolerance_j: n(4)?,
                    maximum_work: values[5].parse::<u64>().map_err(|_| {
                        invalid(format!(
                            "--controls: the last value, MAX_WORK, must be a whole number such as 1000000, not {:?}",
                            values[5]
                        ))
                    })?,
                };
                set_once(&mut controls, value, flag)?;
            }
            "--class" => {
                let values = take(arguments, &mut cursor, 7, flag)?;
                let radius = sourced(&values[2..6])?;
                super::in_metres(flag, radius.bounds())?;
                unique(
                    &mut classes,
                    &values[0],
                    ClassInput {
                        share: values[1].parse()?,
                        radius,
                        state: values[6].clone(),
                    },
                    flag,
                )?;
            }
            "--hazard" => {
                let values = take(arguments, &mut cursor, 15, flag)?;
                let reference_radius = values[1].parse()?;
                super::in_metres(flag, RationalInterval::point(reference_radius))?;
                unique(
                    &mut hazards,
                    &values[0],
                    HazardInput {
                        reference_radius,
                        reference_temperature: kelvin(flag, &values[2..6])?,
                        theta: sourced(&values[6..10])?,
                        temperature_domain: super::in_kelvin(flag, range(&values[10..12])?)?,
                        radius_domain: super::in_metres(flag, range(&values[12..14])?)?,
                        assumption: values[14].clone(),
                    },
                    flag,
                )?;
            }
            "--volume-rate" | "--surface-rate" | "--nucleant-rate" => {
                let values = take(arguments, &mut cursor, 5, flag)?;
                let target = match flag.as_str() {
                    "--volume-rate" => &mut volume,
                    "--surface-rate" => &mut surface,
                    _ => &mut nucleant,
                };
                unique(target, &values[0], sourced(&values[1..5])?, flag)?;
            }
            "--growth-clock" => {
                let values = take(arguments, &mut cursor, 10, flag)?;
                unique(
                    &mut growth_clocks,
                    &values[0],
                    ExponentialGrowthClock {
                        reference_temperature_k: kelvin(flag, &values[1..5])?,
                        temperature_scale_k: sourced(&values[5..9])?,
                        assumption: values[9].clone(),
                    },
                    flag,
                )?;
            }
            "--class-growth" => {
                let class_and_law = take(arguments, &mut cursor, 2, flag)?;
                let value = match class_and_law[1].as_str() {
                    "instantaneous" => {
                        let declaration = take(arguments, &mut cursor, 1, flag)?[0].clone();
                        if declaration.trim().is_empty() {
                            return Err(invalid(
                                "--class-growth instantaneous requires a nonempty source or assumption",
                            ));
                        }
                        GrowthInput {
                            law: GrowthLaw::Instantaneous,
                            declaration,
                        }
                    }
                    "linear" => {
                        let values = take(arguments, &mut cursor, 6, flag)?;
                        let duration_s = sourced(&values[..4])?;
                        GrowthInput {
                            declaration: duration_s.source().to_owned(),
                            law: GrowthLaw::Linear {
                                duration_s,
                                valid_temperature_k: super::in_kelvin(flag, range(&values[4..6])?)?,
                            },
                        }
                    }
                    _ => {
                        return Err(invalid(
                            "--class-growth requires instantaneous SOURCE or linear LO HI KIND SOURCE TMIN TMAX",
                        ));
                    }
                };
                unique(&mut class_growth, &class_and_law[0], value, flag)?;
            }
            "--stage" => {
                let values = take(arguments, &mut cursor, 13, flag)?;
                stages.push(CoupledBathStage::new(
                    &values[0],
                    sourced(&values[1..5])?,
                    kelvin(flag, &values[5..9])?,
                    sourced(&values[9..13])?,
                )?);
            }
            "--population" | "--contact-stage" => return Err(receiver_first(flag)),
            _ if flag.starts_with("--bath-") => return Err(receiver_first(flag)),
            _ => return Err(invalid(format!("unknown option {flag:?}"))),
        }
    }
    if initial_state.ok_or_else(|| missing("--initial-state"))? != "fully-remelted" {
        return Err(invalid(
            "this coupled model requires --initial-state fully-remelted; partial melting needs a retained-seed model",
        ));
    }
    let per_class_growth = match growth.ok_or_else(|| missing("--growth"))?.as_str() {
        "instantaneous" if class_growth.is_empty() => false,
        "instantaneous" => {
            return Err(invalid(
                "--growth instantaneous cannot be mixed with --class-growth; use --growth per-class and declare every class explicitly",
            ));
        }
        "per-class" => true,
        _ => {
            return Err(invalid(
                "--growth requires instantaneous or per-class; finite growth requires a sourced duration and temperature domain for each class",
            ));
        }
    };
    let body = CommonTemperatureBody::new(
        capacity.ok_or_else(|| missing("--heat-capacity-j-k"))?,
        initial.ok_or_else(|| missing("--initial-temperature-k"))?,
        temperature_domain.ok_or_else(|| missing("--temperature-domain"))?,
        melting.ok_or_else(|| missing("--melting-onset-k"))?,
        relaxation.ok_or_else(|| missing("--relaxation-ratio"))?,
        relaxation_limit.ok_or_else(|| missing("--relaxation-limit"))?,
        thermal_assumption.ok_or_else(|| missing("--thermal-assumption"))?,
    )?;
    let mut coupled_classes = Vec::new();
    let mut growth_declarations = BTreeMap::new();
    for (name, class) in classes {
        let growth = if per_class_growth {
            class_growth
                .remove(&name)
                .ok_or_else(|| invalid(format!("missing --class-growth for class {name:?}")))?
        } else {
            GrowthInput {
                law: GrowthLaw::Instantaneous,
                declaration: "explicit global --growth instantaneous assumption".into(),
            }
        };
        growth_declarations.insert(name.clone(), growth.declaration);
        let hazard = hazards
            .remove(&name)
            .ok_or_else(|| invalid(format!("missing --hazard for class {name:?}")))?;
        let volume = volume
            .remove(&name)
            .ok_or_else(|| invalid(format!("missing --volume-rate for class {name:?}")))?;
        let surface = surface
            .remove(&name)
            .ok_or_else(|| invalid(format!("missing --surface-rate for class {name:?}")))?;
        let nucleant = nucleant
            .remove(&name)
            .ok_or_else(|| invalid(format!("missing --nucleant-rate for class {name:?}")))?;
        let card = HazardCard::new(
            hazard.reference_radius,
            volume,
            surface,
            nucleant,
            hazard.temperature_domain,
            hazard.radius_domain,
        )?;
        let law = ExponentialTemperatureHazard::new(
            hazard.reference_temperature,
            hazard.theta,
            hazard.temperature_domain,
            hazard.assumption,
        )?;
        let clock = growth_clocks.remove(&name);
        let entry = CoupledClass::new(
            CapsuleClass::new(
                name,
                class.share,
                class.radius,
                class.state,
                card,
                growth.law,
            )?,
            law,
        )?;
        coupled_classes.push(match clock {
            Some(clock) => entry.with_growth_clock(clock)?,
            None => entry,
        });
    }
    if !hazards.is_empty()
        || !volume.is_empty()
        || !surface.is_empty()
        || !nucleant.is_empty()
        || !class_growth.is_empty()
        || !growth_clocks.is_empty()
    {
        return Err(invalid(
            "a hazard, rate or growth card names an undeclared class; no unused input is silently dropped",
        ));
    }
    let population = CoupledPopulation::new(
        coupled_classes,
        crystallization_energy.ok_or_else(|| missing("--crystallization-energy-j"))?,
        allocation.ok_or_else(|| missing("--energy-allocation"))?,
        body,
    )?;
    Ok(PreparedCoupled {
        population,
        stages,
        controls: controls.ok_or_else(|| missing("--controls"))?,
        growth_declarations,
    })
}
fn object<const N: usize>(fields: [(&str, String); N]) -> String {
    format!(
        "{{{}}}",
        fields
            .into_iter()
            .map(|(key, value)| format!("{}:{value}", string(key)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn array(values: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", values.into_iter().collect::<Vec<_>>().join(","))
}
fn exact(value: RationalInterval, unit: &str) -> String {
    object([
        ("lo", string(&value.lo().to_string())),
        ("hi", string(&value.hi().to_string())),
        ("unit", string(unit)),
    ])
}
fn input(value: &QuantityInput, unit: &str) -> String {
    object([
        ("quantity", exact(value.bounds(), unit)),
        (
            "input_kind",
            string(match value.kind() {
                InputKind::Command => "command",
                InputKind::Specification => "specification",
                InputKind::Measurement => "measurement",
                InputKind::Illustrative => "illustrative",
                InputKind::Derived => "derived",
            }),
        ),
        ("source", string(value.source())),
    ])
}
pub fn report(result: &CoupledRecharge, growth_declarations: &BTreeMap<String, String>) -> String {
    let stages = result
        .stages()
        .iter()
        .zip(result.traces())
        .map(|(stage, trace)| {
            format!(
                r#"{{"label":{},"duration":{},"bath_temperature":{},"conductance":{},{}}}"#,
                string(stage.label()),
                input(stage.duration_s(), "s"),
                input(stage.bath_temperature_k(), "K"),
                input(stage.conductance_w_k(), "W/K"),
                trace_fields(trace),
            )
        });
    report_trajectory(
        result.population(),
        result.controls(),
        array(stages),
        growth_declarations,
    )
}

/// The shared scientific inputs and diagnostics, with a caller-owned thermal boundary report.
/// This formatter performs no integration and cannot introduce a new population or select inputs.
pub fn report_trajectory(
    population: &CoupledPopulation,
    controls: CoupledControls,
    stages: String,
    growth_declarations: &BTreeMap<String, String>,
) -> String {
    let body = population.body();
    let classes = population
        .classes()
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let class = entry.class();
            let hazard = class.hazard();
            let law = entry.temperature_hazard();
            object([
                ("name", string(class.name())),
                (
                    "crystallization_energy_share",
                    string(&class.latent_share().to_string()),
                ),
                (
                    "full_crystallization_energy_j",
                    string(
                        &population
                            .class_crystallization_energy_j(index)
                            .expect("checked original inventory")
                            .to_string(),
                    ),
                ),
                ("radius", input(class.radius_m(), "m")),
                ("state", string(class.state())),
                (
                    "growth",
                    string(match class.growth() {
                        GrowthLaw::Instantaneous => "instantaneous",
                        GrowthLaw::Linear { .. } => "linear",
                    }),
                ),
                (
                    "growth_duration",
                    match class.growth() {
                        GrowthLaw::Instantaneous => "null".into(),
                        GrowthLaw::Linear { duration_s, .. } => input(duration_s, "s"),
                    },
                ),
                (
                    "growth_temperature_domain",
                    match class.growth() {
                        GrowthLaw::Instantaneous => "null".into(),
                        GrowthLaw::Linear {
                            valid_temperature_k,
                            ..
                        } => exact(*valid_temperature_k, "K"),
                    },
                ),
                (
                    "growth_clock",
                    entry.growth_clock().map_or_else(
                        || "null".to_owned(),
                        |clock| {
                            object([
                                ("law", string("exp(-(T_specimen-T_ref)/theta_growth)")),
                                (
                                    "reference_temperature",
                                    input(&clock.reference_temperature_k, "K"),
                                ),
                                ("temperature_scale", input(&clock.temperature_scale_k, "K")),
                                ("assumption", string(&clock.assumption)),
                            ])
                        },
                    ),
                ),
                (
                    "growth_declaration",
                    growth_declarations
                        .get(class.name())
                        .map(|declaration| string(declaration))
                        .unwrap_or_else(|| "null".into()),
                ),
                (
                    "reference_radius_m",
                    string(&hazard.reference_radius_m().to_string()),
                ),
                (
                    "volume_reference_rate",
                    input(hazard.volume_at_reference_per_s(), "1/s"),
                ),
                (
                    "surface_reference_rate",
                    input(hazard.surface_at_reference_per_s(), "1/s"),
                ),
                (
                    "nucleant_reference_rate",
                    input(hazard.nucleant_per_s(), "1/s"),
                ),
                (
                    "reference_temperature",
                    input(law.reference_temperature_k(), "K"),
                ),
                ("theta", input(law.temperature_scale_k(), "K")),
                ("temperature_domain", exact(law.valid_temperature_k(), "K")),
                ("radius_domain", exact(hazard.valid_radius_m(), "m")),
                ("temperature_law_assumption", string(law.assumption())),
            ])
        });
    object([
        ("kind", string("coupled_pcm_recharge")),
        ("model_status", string("Estimated")),
        ("admitted", "false".into()),
        ("grants", "[]".into()),
        (
            "model",
            string(
                "common-temperature population; exponential temperature-dependent hazards; instantaneous or finite linear growth per class with optional specimen-temperature growth clock",
            ),
        ),
        (
            "fraction_semantics",
            object([
                (
                    "survival",
                    string("fraction of original class that has never nucleated"),
                ),
                (
                    "nucleated_growing_fraction",
                    string(
                        "fraction of original capsules that have nucleated but have not completed growth; not their remaining crystal or energy fraction",
                    ),
                ),
                (
                    "nucleated_uncrystallized_fraction",
                    string(
                        "remaining uncrystallized inventory within already nucleated capsules, divided by the original class inventory",
                    ),
                ),
                (
                    "crystallized_fraction",
                    string(
                        "crystallized fraction of the original class inventory; differs from 1-survival during finite growth",
                    ),
                ),
                (
                    "uncrystallized_fraction",
                    string(
                        "survival plus nucleated_uncrystallized_fraction; multiplies original class energy to give remaining crystallization energy",
                    ),
                ),
            ]),
        ),
        ("initial_state", string("fully-remelted")),
        ("physical_uncertainty_enclosure", "false".into()),
        (
            "numerical_error_scope",
            string(
                "local step-doubling estimates only; finite growth uses unscaled state and retained-survival-history discrepancies and any declared growth-clock change, instantaneous-only populations use endpoint discrepancies divided by three; not certified truncation bounds or global error guarantees",
            ),
        ),
        (
            "thermal_body",
            object([
                (
                    "sensible_heat_capacity",
                    input(body.sensible_heat_capacity_j_k(), "J/K"),
                ),
                (
                    "initial_temperature",
                    input(body.initial_temperature_k(), "K"),
                ),
                ("temperature_domain", exact(body.valid_temperature_k(), "K")),
                ("melting_onset", input(body.melting_onset_k(), "K")),
                ("relaxation_ratio", input(body.relaxation_ratio(), "1")),
                (
                    "maximum_relaxation_ratio",
                    string(&body.maximum_relaxation_ratio().to_string()),
                ),
                ("declaration", string(body.declaration())),
            ]),
        ),
        (
            "crystallization_energy",
            input(population.crystallization_energy_j(), "J/specimen"),
        ),
        (
            "energy_allocation_assumption",
            string(population.energy_allocation_assumption()),
        ),
        ("classes", array(classes)),
        (
            "controls",
            object([
                ("maximum_step_s", controls.maximum_step_s.to_string()),
                ("minimum_step_s", controls.minimum_step_s.to_string()),
                (
                    "temperature_tolerance_k",
                    controls.temperature_tolerance_k.to_string(),
                ),
                (
                    "fraction_tolerance",
                    controls.fraction_tolerance.to_string(),
                ),
                (
                    "energy_tolerance_j",
                    controls.energy_tolerance_j.to_string(),
                ),
                ("maximum_work", controls.maximum_work.to_string()),
            ]),
        ),
        ("stages", stages),
        (
            "limitations",
            string(
                "Finite growth uses a sourced reference duration. The optional exponential growth clock slows as the specimen warms over its declared sub-melting domain. Remelting, internal temperature gradients, leakage, phase-path inference and product admission are outside this model. Original classes, growing cohorts and crystallization energies are retained across every stage.",
            ),
        ),
    ])
}

/// Shared specimen fields for either a prescribed bath or an explicitly evolving receiver.
pub fn trace_json(trace: &CoupledTrace) -> String {
    format!("{{{}}}", trace_fields(trace))
}

fn trace_fields(trace: &CoupledTrace) -> String {
    let diagnostic = &trace.diagnostics;
    let record = object([
        ("elapsed_s", string(&trace.elapsed_s.to_string())),
        ("temperature_k", trace.temperature_k.to_string()),
        (
            "crystallized_energy_fraction",
            trace.crystallized_energy_fraction.to_string(),
        ),
        (
            "uncrystallized_energy_fraction",
            trace.uncrystallized_energy_fraction.to_string(),
        ),
        (
            "released_crystallization_energy_j",
            trace.released_crystallization_energy_j.to_string(),
        ),
        (
            "remaining_crystallization_energy_j",
            trace.remaining_crystallization_energy_j.to_string(),
        ),
        (
            "sensible_energy_change_j",
            trace.sensible_energy_change_j.to_string(),
        ),
        (
            "boundary_heat_into_specimen_j",
            trace.boundary_heat_j.to_string(),
        ),
        ("energy_residual_j", trace.energy_residual_j.to_string()),
        (
            "classes",
            array(trace.classes.iter().map(|class| {
                object([
                    ("name", string(&class.name)),
                    ("survival", class.survival.to_string()),
                    (
                        "effective_growth_time_s",
                        class
                            .effective_growth_time_s
                            .map_or_else(|| "null".to_owned(), |seconds| seconds.to_string()),
                    ),
                    (
                        "nucleated_growing_fraction",
                        class.nucleated_growing_fraction.to_string(),
                    ),
                    (
                        "nucleated_uncrystallized_fraction",
                        class.nucleated_uncrystallized_fraction.to_string(),
                    ),
                    (
                        "crystallized_fraction",
                        class.crystallized_fraction.to_string(),
                    ),
                    (
                        "uncrystallized_fraction",
                        class.uncrystallized_fraction.to_string(),
                    ),
                    (
                        "full_crystallization_energy_j",
                        class.full_crystallization_energy_j.to_string(),
                    ),
                    (
                        "released_crystallization_energy_j",
                        class.released_crystallization_energy_j.to_string(),
                    ),
                    (
                        "remaining_crystallization_energy_j",
                        class.remaining_crystallization_energy_j.to_string(),
                    ),
                ])
            })),
        ),
        (
            "numerical_diagnostics",
            object([
                (
                    "accepted_substeps",
                    diagnostic.accepted_substeps.to_string(),
                ),
                ("attempted_steps", diagnostic.attempted_steps.to_string()),
                ("work_evaluations", diagnostic.work_evaluations.to_string()),
                (
                    "maximum_accepted_local_temperature_error_k",
                    diagnostic
                        .maximum_accepted_local_temperature_error_k
                        .to_string(),
                ),
                (
                    "maximum_accepted_local_fraction_error",
                    diagnostic.maximum_accepted_local_fraction_error.to_string(),
                ),
                (
                    "maximum_latent_solve_residual_j",
                    diagnostic.maximum_latent_solve_residual_j.to_string(),
                ),
                (
                    "maximum_absolute_energy_residual_j",
                    diagnostic.maximum_absolute_energy_residual_j.to_string(),
                ),
            ]),
        ),
    ]);
    record[1..record.len() - 1].to_owned()
}

fn help_json() -> String {
    object([
        ("kind", string("help")),
        ("example", string("coupled_recharge")),
        ("quantity_syntax", string("LO HI KIND SOURCE; kinds specification, measurement, illustrative; this solver requires LO=HI and never selects a nominal")),
        ("required", array([
            "--initial-state fully-remelted", "--growth instantaneous|per-class",
            "--heat-capacity-j-k LO HI KIND SOURCE",
            "--initial-temperature-k LO HI KIND SOURCE",
            "--temperature-domain MIN_K MAX_K",
            "--melting-onset-k LO HI KIND SOURCE",
            "--relaxation-ratio LO HI KIND SOURCE", "--relaxation-limit MAX",
            "--thermal-assumption TEXT", "--crystallization-energy-j LO HI KIND SOURCE",
            "--energy-allocation TEXT",
            "--controls MAX_STEP_S MIN_STEP_S TEMP_TOL_K FRACTION_TOL ENERGY_TOL_J MAX_WORK",
        ].into_iter().map(string))),
        ("repeatable", array([
            "--class NAME ENERGY_SHARE RADIUS_LO RADIUS_HI KIND RADIUS_SOURCE STATE",
            "--hazard NAME REF_RADIUS TREF_LO TREF_HI KIND TREF_SOURCE THETA_LO THETA_HI KIND THETA_SOURCE TMIN TMAX RMIN RMAX ASSUMPTION",
            "--volume-rate NAME LO HI KIND SOURCE",
            "--surface-rate NAME LO HI KIND SOURCE",
            "--nucleant-rate NAME LO HI KIND SOURCE",
            "--class-growth NAME instantaneous SOURCE (only with --growth per-class)",
            "--class-growth NAME linear LO HI KIND SOURCE TMIN TMAX (only with --growth per-class)",
            "--growth-clock NAME TREF_LO_K TREF_HI_K KIND SOURCE THETA_LO_K THETA_HI_K KIND SOURCE ASSUMPTION (optional for finite growth)",
            "--stage LABEL DURATION_LO DURATION_HI KIND TIME_SOURCE BATH_LO BATH_HI KIND BATH_SOURCE G_LO G_HI KIND CONDUCTANCE_SOURCE",
        ].into_iter().map(string))),
        ("scope", string("Every class requires all three reference rate components and its hazard law. Per-class growth requires exactly one explicit law for every class; global instantaneous growth cannot be mixed with per-class declarations. Linear growth needs a positive sourced duration at its reference temperature. An optional growth-clock card specifies a separate growth scale in kelvin. The class growth domain must cover the whole body domain. Chronological stages retain survival and growing cohorts. Specimen sensible C includes inert dilution. Q is a separately sourced crystallization exotherm, not melting DSC. All temperatures must stay inside the declared strictly sub-melting domain. Either the specimen stays inside even if all the remaining heat is released at once, or at the upper end the surroundings take up at least as much heat as the capsules can still release there.")),
        ("model_status", string("Estimated")),
        ("admitted", "false".into()),
        ("grants", "[]".into()),
    ])
}
