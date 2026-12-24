//! Native synthetic recipe → core inventory → recharge → next-melt capacity.
//! The DSC record is a clearly labelled API fixture, never acquired evidence.

use super::pcm_fixture as fixture;

use std::collections::BTreeSet;
use std::process::ExitCode;

use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_meso::pcm_inventory::BoundIsothermalRecharge;
use fchem_rung_meso::pcm_population::{GrowthLaw, HazardCard, ThermalReduction};

pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let arguments = process_arguments();
    let outcome = match arguments {
        Ok(arguments) => execute(&arguments),
        Err(error) => refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Use --help for the bounded synthetic foam-recharge control; exact integers, decimals and rational values are accepted.",
    )
}

/// The ceiling of the record path (`fchem_formulation`'s weighed calorimetry): no core melts with more than 3000 J/g.
/// Water takes 334, erythritol about 340 and LiF about 1000. Above it, the value is in J/kg.
fn per_gram(enthalpy: RationalInterval) -> Result<RationalInterval> {
    if enthalpy.hi() > Rational::integer(3_000) {
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            format!(
                "--enthalpy-j-g-core: [{}, {}] J/g-core exceeds the 3000 J/g-core physical ceiling",
                enthalpy.lo(),
                enthalpy.hi()
            ),
            "Give the melting enthalpy per gram of core. J/kg divided by 1000 is J/g.",
        ));
    }
    Ok(enthalpy)
}

fn bounded(arguments: &[String]) -> Result<()> {
    if arguments.len() > 32
        || arguments.iter().any(|value| value.len() > 1024)
        || arguments.iter().map(String::len).sum::<usize>() > 8192
    {
        return Err(invalid(
            "arguments exceed the 32-item, 1024-byte/item or 8192-byte total limit",
        ));
    }
    Ok(())
}

fn process_arguments() -> Result<Vec<String>> {
    let mut arguments = Vec::new();
    for argument in std::env::args_os().skip(1).take(33) {
        arguments.push(
            argument
                .into_string()
                .map_err(|_| invalid("arguments must be UTF-8"))?,
        );
        bounded(&arguments)?;
    }
    Ok(arguments)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => refused(error),
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    bounded(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let mut options = fixture::Options::defaults()?;
    let mut time = Rational::integer(600);
    let mut seen = BTreeSet::new();
    let mut cursor = 0;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        if !seen.insert(flag.as_str()) {
            return Err(invalid(format!("{flag} may occur only once")));
        }
        let count = match flag.as_str() {
            "--time" | "--batch-scale" => 1,
            "--retained-co2" | "--enthalpy-j-g-core" | "--growth-seconds" => 2,
            "--surface" => 0,
            _ => return Err(invalid(format!("unknown option {flag:?}"))),
        };
        let values = arguments
            .get(cursor..cursor + count)
            .ok_or_else(|| invalid(format!("{flag} requires {count} value(s)")))?;
        cursor += count;
        match flag.as_str() {
            "--time" => time = values[0].parse()?,
            "--batch-scale" => options.batch_scale = values[0].parse()?,
            "--retained-co2" => {
                options.retained_co2_fraction = fixture::bounds(&values[0], &values[1])?
            }
            "--enthalpy-j-g-core" => {
                options.enthalpy_j_per_g_core = per_gram(fixture::bounds(&values[0], &values[1])?)?
            }
            "--growth-seconds" => {
                options.growth_duration_s = Some(fixture::bounds(&values[0], &values[1])?)
            }
            "--surface" => options.surface = true,
            _ => unreachable!("known flags were checked above"),
        }
    }
    let fixture = fixture::build(&options)?;
    let inventory = fixture.bind()?;
    let result = inventory.isothermal_recharge(
        fixture::illustrative(
            fixture::bounds("295", "295")?,
            "synthetic imposed core temperature",
        )?,
        fixture::illustrative(
            RationalInterval::point(time),
            "synthetic selected hold duration",
        )?,
    )?;
    Ok(output_json(&result))
}

fn string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c <= '\u{1f}' => output.push_str(&format!("\\u{:04x}", c as u32)),
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

fn object<const N: usize>(fields: [(&str, String); N]) -> String {
    format!(
        "{{{}}}",
        fields
            .into_iter()
            .map(|(name, value)| { format!("{}:{value}", string(name)) })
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

fn interval(value: Interval, unit: &str) -> String {
    object([
        ("lo", value.lo().to_string()),
        ("hi", value.hi().to_string()),
        ("unit", string(unit)),
    ])
}

fn sourced(value: &QuantityInput, unit: &str) -> String {
    object([
        ("quantity", exact(value.bounds(), unit)),
        (
            "input_kind",
            string(match value.kind() {
                InputKind::Command => "command",
                InputKind::Specification => "specification",
                InputKind::Measurement => "measurement-api synthetic fixture",
                InputKind::Illustrative => "illustrative",
                InputKind::Derived => "derived",
            }),
        ),
        ("source", string(value.source())),
    ])
}

fn hazard(card: &HazardCard) -> String {
    object([
        (
            "reference_radius_m",
            string(&card.reference_radius_m().to_string()),
        ),
        (
            "volume_rate",
            sourced(card.volume_at_reference_per_s(), "1/s"),
        ),
        (
            "surface_rate",
            sourced(card.surface_at_reference_per_s(), "1/s"),
        ),
        ("nucleant_rate", sourced(card.nucleant_per_s(), "1/s")),
        ("temperature_domain", exact(card.valid_temperature_k(), "K")),
        ("radius_domain", exact(card.valid_radius_m(), "m")),
    ])
}

fn thermal(card: &ThermalReduction) -> String {
    object([
        (
            "driving_temperature",
            string(card.driving_temperature().as_str()),
        ),
        ("temperature_domain", exact(card.temperature_k(), "K")),
        ("hold_domain", exact(card.hold_s(), "s")),
        ("feedback_ratio", sourced(card.feedback_ratio(), "1")),
        ("relaxation_ratio", sourced(card.relaxation_ratio(), "1")),
        (
            "max_feedback_ratio",
            string(&card.max_feedback_ratio().to_string()),
        ),
        (
            "max_relaxation_ratio",
            string(&card.max_relaxation_ratio().to_string()),
        ),
        ("declaration", string(card.declaration())),
    ])
}

fn output_json(result: &BoundIsothermalRecharge) -> String {
    let inventory = result.inventory();
    let batch = inventory.gas().bound();
    let card = inventory.melting_card();
    let binding = inventory.binding();
    let full = inventory.full_melting_budget();
    let capacity = result.capacity();
    let classes = result
        .recharge()
        .population()
        .classes()
        .iter()
        .zip(result.recharge().classes())
        .map(|(class, trace)| {
            let growth = match class.growth() {
                GrowthLaw::Instantaneous => object([("kind", string("instantaneous"))]),
                GrowthLaw::Linear {
                    duration_s,
                    valid_temperature_k,
                } => object([
                    ("kind", string("linear")),
                    ("duration", sourced(duration_s, "s")),
                    ("temperature_domain", exact(*valid_temperature_k, "K")),
                ]),
            };
            object([
                ("name", string(class.name())),
                (
                    "latent_capacity_share",
                    string(&class.latent_share().to_string()),
                ),
                ("radius", sourced(class.radius_m(), "m")),
                ("state", string(class.state())),
                ("hazard_card", hazard(class.hazard())),
                ("growth", growth),
                ("hazard", exact(trace.hazard_per_s, "1/s")),
                ("survival", interval(trace.survival, "1")),
                (
                    "crystallized_fraction",
                    interval(trace.crystallized_fraction, "1"),
                ),
            ])
        });
    object([
        ("schema", string("fchem.foam-recharge.v1")),
        ("ok", "true".into()),
        ("model_status", string("Estimated")),
        ("authority", string("unadmitted")),
        ("grants", "[]".into()),
        ("evidence_origin", string("synthetic")),
        ("measured_data", "false".into()),
        (
            "scope",
            string(
                "conditional next-melt capacity under the reference protocol; not heat release or a contact-cooling prediction",
            ),
        ),
        (
            "formulation_id",
            string(&binding.expected_formulation.display()),
        ),
        ("capsule_id", string(&binding.expected_capsule.display())),
        ("capsule_slot", string(&binding.capsule_slot)),
        ("specimen_state", string(&binding.specimen_state)),
        ("transfer_assumption", string(&binding.transfer_assumption)),
        (
            "recharge_cycle_index",
            binding.recharge_cycle_index.to_string(),
        ),
        (
            "recipe",
            array(batch.formulation().slots().iter().map(|(name, slot)| {
                object([
                    ("slot", string(name)),
                    ("ingredient_id", string(&slot.ingredient().display())),
                    ("role", string(&format!("{:?}", slot.role()))),
                    ("mass_g", string(&batch.slot_masses_g()[name].to_string())),
                ])
            })),
        ),
        (
            "pu_inputs",
            object([
                (
                    "hydroxyl",
                    array(batch.binding().hydroxyl.iter().map(|(name, oh)| {
                        object([
                            ("slot", string(name)),
                            ("OH_number", sourced(oh.input(), "mg KOH/g")),
                        ])
                    })),
                ),
                (
                    "NCO_content",
                    sourced(batch.binding().nco_content.input(), "%"),
                ),
                (
                    "target_index",
                    string(&batch.binding().target_index.value().to_string()),
                ),
                ("supplied_index", exact(batch.supplied_index(), "index")),
                (
                    "commanded_water_mass_g",
                    string(&batch.commanded_water_mass_g().to_string()),
                ),
                (
                    "residual_water_g",
                    sourced(
                        batch
                            .binding()
                            .residual_water_g
                            .as_ref()
                            .expect("fixture declares water"),
                        "g",
                    ),
                ),
                ("inactive_capsule", string(&batch.binding().inactive["pcm"])),
            ]),
        ),
        (
            "inventory",
            object([
                ("batch_mass_g", string(&batch.batch_mass_g().to_string())),
                (
                    "capsule_mass_g",
                    string(&inventory.composition().capsule_mass_g().to_string()),
                ),
                (
                    "within_capsule_core_share",
                    exact(inventory.composition().capsule_core_share(), "g/g capsule"),
                ),
                (
                    "retained_co2_fraction",
                    sourced(inventory.gas().retained_fraction(), "1"),
                ),
                (
                    "escaped_co2",
                    exact(inventory.composition().escaped_co2_mass_g(), "g"),
                ),
                ("full_melting_total", exact(full.total_batch_j, "J")),
                (
                    "full_melting_per_final_g",
                    exact(full.per_final_g_j, "J/g final article"),
                ),
            ]),
        ),
        (
            "melting_reference",
            object([
                ("acquired", "false".into()),
                ("record_hash", string(&card.record().doc_hash().to_hex())),
                ("record_revision", string(card.record().revision())),
                ("core_id", string(&card.core().display())),
                ("branch", string("melting")),
                ("mass_basis", string("core")),
                (
                    "enthalpy",
                    sourced(card.enthalpy_j_per_g_core(), "J/g core"),
                ),
                (
                    "scan_rate_k_min",
                    string(&card.scan().scan_rate_k_per_min.to_string()),
                ),
                ("cycle_index", card.scan().cycle_index.to_string()),
                ("thermal_history", string(&card.scan().thermal_history)),
            ]),
        ),
        (
            "thermal_reduction",
            thermal(inventory.population().thermal()),
        ),
        (
            "temperature",
            sourced(result.recharge().temperature_k(), "K"),
        ),
        ("hold", sourced(result.recharge().hold_s(), "s")),
        ("classes", array(classes)),
        (
            "recovered_latent_fraction",
            interval(result.recharge().recovered_fraction(), "1"),
        ),
        (
            "uncrystallized_latent_fraction",
            interval(result.recharge().uncrystallized_fraction(), "1"),
        ),
        (
            "never_nucleated_latent_fraction",
            interval(result.recharge().never_nucleated_fraction(), "1"),
        ),
        (
            "available_melting_total",
            interval(capacity.available_total_j, "J"),
        ),
        (
            "available_melting_per_final_g",
            interval(capacity.available_j_per_final_g, "J/g final article"),
        ),
        (
            "unrecharged_melting_total",
            interval(capacity.unrecharged_total_j, "J"),
        ),
        (
            "unrecharged_melting_per_final_g",
            interval(capacity.unrecharged_j_per_final_g, "J/g final article"),
        ),
        (
            "capacity_balance_residual",
            interval(capacity.capacity_balance_residual_j, "J"),
        ),
        (
            "integrity_identified_set",
            exact(result.recharge().intact_shell_identified_set(), "1"),
        ),
        ("retained_core_reservoirs", "null".into()),
        ("crystallization_heat", "null".into()),
        ("physical_recharge_claim", string("Indeterminate")),
    ])
}

fn refused(error: Refusal) -> CliOutcome {
    CliOutcome {
        output: object([
            ("schema", string("fchem.refusal.v1")),
            ("ok", "false".into()),
            ("code", string(error.code.as_str())),
            ("reason", string(&error.reason)),
            (
                "next_actions",
                array(error.next_actions.iter().map(|value| string(value))),
            ),
        ]),
        exit_code: 2,
    }
}

fn help_json() -> String {
    object([
        ("schema", string("fchem.foam-recharge.help.v1")),
        ("ok", "true".into()),
        ("scope", string("synthetic 100 g foam recipe, not a production formulation or measured dataset")),
        ("options", array([
            "--time SECONDS (default 600; domain 0..30000)",
            "--batch-scale FACTOR (positive; default 1)",
            "--retained-co2 LO HI (fraction of generated CO2 retained; default 1/5 2/5)",
            "--enthalpy-j-g-core LO HI (synthetic melting-card fixture; default 180 190)",
            "--growth-seconds LO HI (positive linear-growth duration; default instantaneous)",
            "--surface (surface rather than volume nucleation scaling)",
        ].into_iter().map(string))),
        ("notes", array([
            "Every result retains the actual recipe, core, shell, DSC reference, mass support and population inputs.",
            "The synthetic DSC record exercises a measured-input API; no physical measurement was acquired.",
            "Available melting capacity requires a later complete melt under the reference protocol; it is not crystallization heat or cooling power.",
        ].into_iter().map(string))),
    ])
}
