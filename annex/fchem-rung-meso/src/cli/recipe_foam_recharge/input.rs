//! Bounded sourced declarations; no default material, kinetics or history.

use std::collections::{BTreeMap, BTreeSet};

use super::bound_pu::design::{invalid, missing, take};
use super::bound_pu::{set_once, sourced};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{IngredientId, QuantityInput};
use fchem_rung_meso::pcm_history::{
    HistoryKinetics, HistorySegment, MAX_HISTORY_CELLS, MAX_HISTORY_STAGES,
};
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, MAX_CLASSES,
    ThermalReduction,
};

pub(super) struct MaterialBinding {
    pub capsule_slot: String,
    pub expected_capsule: IngredientId,
    pub cycle: u32,
    pub specimen_state: String,
    pub transfer_assumption: String,
}

#[derive(Clone, Copy)]
pub(super) enum InventoryInput<'a> {
    Foam(&'a [String]),
    Weighed {
        recipe: &'a str,
        record: &'a str,
        checks: super::composition::Checks,
    },
}

pub(super) struct Parsed<'a> {
    pub population: CapsulePopulation,
    pub segments: Vec<HistorySegment>,
    pub binding: MaterialBinding,
    pub growth_declarations: BTreeMap<String, String>,
    pub inventory: InventoryInput<'a>,
}

struct ClassInput {
    share: Rational,
    radius: QuantityInput,
    state: String,
}

struct StageInput {
    name: String,
    duration: QuantityInput,
    temperature: QuantityInput,
}

struct GrowthInput {
    law: GrowthLaw,
    declaration: String,
}

struct ThermalInput {
    driving: DrivingTemperature,
    temperature: RationalInterval,
    cumulative_time: RationalInterval,
    max_feedback: Rational,
    max_relaxation: Rational,
    declaration: String,
}

fn range(fields: &[String]) -> Result<RationalInterval> {
    RationalInterval::new(fields[0].parse()?, fields[1].parse()?)
}

/// Two bounds of a temperature. `flag` gave them.
fn kelvin(flag: &str, fields: &[String]) -> Result<RationalInterval> {
    crate::cli::in_kelvin(flag, range(fields)?)
}

fn label(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(invalid(format!(
            "{field} must be a nonblank declaration of at most 512 bytes"
        )));
    }
    Ok(())
}

fn unique<K: Ord, V>(map: &mut BTreeMap<K, V>, key: K, value: V, field: &str) -> Result<()> {
    if map.insert(key, value).is_some() {
        return Err(invalid(format!("duplicate {field} declaration")));
    }
    Ok(())
}

pub(super) fn parse(arguments: &[String]) -> Result<Parsed<'_>> {
    let mut cursor = 0;
    let mut binding = None;
    let mut thermal = None;
    let mut feedback = None;
    let mut relaxation = None;
    let mut classes = BTreeMap::new();
    let mut growth = BTreeMap::new();
    let mut stage_growth = BTreeMap::new();
    let mut stages = Vec::new();
    let mut stage_names = BTreeSet::new();
    let mut hazards = BTreeMap::new();
    // Consume the delimiter only at an option boundary: a source named --foam
    // remains a source. The shared adapter owns the entire remaining tail.
    let inventory = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--foam FOAM_ARGUMENTS or --weighed-article RECIPE RECORD"))?;
        cursor += 1;
        match flag.as_str() {
            "--foam" => break InventoryInput::Foam(&arguments[cursor..]),
            "--weighed-article" => {
                let fields = take(arguments, &mut cursor, 2, flag)?;
                let checks = super::composition::checks(&arguments[cursor..])?;
                break InventoryInput::Weighed {
                    recipe: &fields[0],
                    record: &fields[1],
                    checks,
                };
            }
            "--population-binding" => {
                let fields = take(arguments, &mut cursor, 5, flag)?;
                label(&fields[0], "capsule slot")?;
                label(&fields[3], "specimen state")?;
                label(&fields[4], "melting-capacity transfer assumption")?;
                set_once(
                    &mut binding,
                    MaterialBinding {
                        capsule_slot: fields[0].clone(),
                        expected_capsule: IngredientId::from_display(&fields[1])?,
                        cycle: fields[2].parse().map_err(|_| {
                            invalid("recharge cycle must be a nonnegative integer within u32")
                        })?,
                        specimen_state: fields[3].clone(),
                        transfer_assumption: fields[4].clone(),
                    },
                    flag,
                )?;
            }
            "--class" => {
                if classes.len() == MAX_CLASSES {
                    return Err(invalid(format!(
                        "at most {MAX_CLASSES} classes are supported"
                    )));
                }
                let fields = take(arguments, &mut cursor, 7, flag)?;
                label(&fields[0], "class name")?;
                let radius = sourced(&fields[2..6])?;
                crate::cli::in_metres(flag, radius.bounds())?;
                unique(
                    &mut classes,
                    fields[0].clone(),
                    ClassInput {
                        share: fields[1].parse()?,
                        radius,
                        state: fields[6].clone(),
                    },
                    "population class",
                )?;
            }
            "--growth-linear" | "--growth-instantaneous" => {
                let fields = take(
                    arguments,
                    &mut cursor,
                    if flag == "--growth-linear" { 7 } else { 2 },
                    flag,
                )?;
                let value = if flag == "--growth-linear" {
                    let duration = sourced(&fields[1..5])?;
                    GrowthInput {
                        declaration: duration.source().to_owned(),
                        law: GrowthLaw::Linear {
                            duration_s: duration,
                            valid_temperature_k: kelvin(flag, &fields[5..7])?,
                        },
                    }
                } else {
                    label(&fields[1], "instantaneous-growth approximation source")?;
                    GrowthInput {
                        law: GrowthLaw::Instantaneous,
                        declaration: fields[1].clone(),
                    }
                };
                unique(&mut growth, fields[0].clone(), value, "class growth law")?;
            }
            "--stage-growth-linear" => {
                if stage_growth.len() == MAX_HISTORY_CELLS {
                    return Err(invalid(
                        "stage growth cards exceed the class-stage envelope",
                    ));
                }
                let fields = take(arguments, &mut cursor, 8, flag)?;
                unique(
                    &mut stage_growth,
                    (fields[0].clone(), fields[1].clone()),
                    (sourced(&fields[2..6])?, kelvin(flag, &fields[6..8])?),
                    "stage/class growth duration",
                )?;
            }
            "--stage" => {
                if stages.len() == MAX_HISTORY_STAGES {
                    return Err(invalid(format!(
                        "at most {MAX_HISTORY_STAGES} chronological stages are supported"
                    )));
                }
                let fields = take(arguments, &mut cursor, 9, flag)?;
                label(&fields[0], "history stage")?;
                if !stage_names.insert(fields[0].clone()) {
                    return Err(invalid("history stage labels must be unique"));
                }
                let temperature = sourced(&fields[5..9])?;
                crate::cli::in_kelvin(flag, temperature.bounds())?;
                stages.push(StageInput {
                    name: fields[0].clone(),
                    duration: sourced(&fields[1..5])?,
                    temperature,
                });
            }
            "--hazard" => {
                if hazards.len() == MAX_HISTORY_CELLS {
                    return Err(invalid(format!(
                        "at most {MAX_HISTORY_CELLS} class-stage hazard cards are supported"
                    )));
                }
                let fields = take(arguments, &mut cursor, 19, flag)?;
                let reference = fields[2].parse::<Rational>()?;
                crate::cli::in_metres(flag, RationalInterval::new(reference, reference)?)?;
                let card = HazardCard::new(
                    reference,
                    sourced(&fields[7..11])?,
                    sourced(&fields[11..15])?,
                    sourced(&fields[15..19])?,
                    kelvin(flag, &fields[3..5])?,
                    crate::cli::in_metres(flag, range(&fields[5..7])?)?,
                )?;
                unique(
                    &mut hazards,
                    (fields[0].clone(), fields[1].clone()),
                    card,
                    "stage/class hazard card",
                )?;
            }
            "--thermal-reduction" => {
                let fields = take(arguments, &mut cursor, 8, flag)?;
                let driving = match fields[0].as_str() {
                    "furnace" => DrivingTemperature::Furnace,
                    "pan" => DrivingTemperature::Pan,
                    "matrix" => DrivingTemperature::Matrix,
                    "shell" => DrivingTemperature::Shell,
                    "core" => DrivingTemperature::Core,
                    _ => return Err(invalid("unknown driving-temperature location")),
                };
                set_once(
                    &mut thermal,
                    ThermalInput {
                        driving,
                        temperature: kelvin(flag, &fields[1..3])?,
                        cumulative_time: range(&fields[3..5])?,
                        max_feedback: fields[5].parse()?,
                        max_relaxation: fields[6].parse()?,
                        declaration: fields[7].clone(),
                    },
                    flag,
                )?;
            }
            "--feedback-ratio" => set_once(
                &mut feedback,
                sourced(take(arguments, &mut cursor, 4, flag)?)?,
                flag,
            )?,
            "--relaxation-ratio" => set_once(
                &mut relaxation,
                sourced(take(arguments, &mut cursor, 4, flag)?)?,
                flag,
            )?,
            _ => return Err(invalid(format!("unknown recipe-recharge option {flag:?}"))),
        }
    };
    let binding = binding.ok_or_else(|| missing("--population-binding"))?;
    let thermal = thermal.ok_or_else(|| missing("--thermal-reduction"))?;
    let thermal = ThermalReduction::new(
        thermal.driving,
        thermal.temperature,
        thermal.cumulative_time,
        feedback.ok_or_else(|| missing("--feedback-ratio"))?,
        relaxation.ok_or_else(|| missing("--relaxation-ratio"))?,
        thermal.max_feedback,
        thermal.max_relaxation,
        thermal.declaration,
    )?;
    let first = stages.first().ok_or_else(|| missing("--stage"))?;
    if classes.is_empty() {
        return Err(missing("--class"));
    }
    if classes
        .len()
        .checked_mul(stages.len())
        .is_none_or(|cells| cells > MAX_HISTORY_CELLS)
    {
        return Err(invalid(
            "population and history exceed the class-stage work envelope",
        ));
    }
    if growth.keys().any(|name| !classes.contains_key(name)) {
        return Err(invalid(
            "a growth declaration names an unknown population class",
        ));
    }
    if hazards
        .keys()
        .any(|(stage, class)| !stage_names.contains(stage) || !classes.contains_key(class))
    {
        return Err(invalid(
            "a hazard card names an unknown stage or population class",
        ));
    }
    let mut population = Vec::with_capacity(classes.len());
    let mut growth_declarations = BTreeMap::new();
    for (name, class) in classes {
        let growth = growth
            .get(&name)
            .ok_or_else(|| missing(&format!("growth law for class {name:?}")))?;
        let hazard = hazards
            .get(&(first.name.clone(), name.clone()))
            .ok_or_else(|| {
                missing(&format!(
                    "--hazard for stage {:?}, class {name:?}",
                    first.name
                ))
            })?;
        population.push(CapsuleClass::new(
            name.clone(),
            class.share,
            class.radius,
            class.state,
            hazard.clone(),
            growth.law.clone(),
        )?);
        growth_declarations.insert(name, growth.declaration.clone());
    }
    let population = CapsulePopulation::new(population, thermal.clone())?;
    let segments = stages
        .into_iter()
        .map(|stage| {
            let cards = population
                .classes()
                .iter()
                .map(|class| {
                    let key = (stage.name.clone(), class.name().to_owned());
                    let card = hazards.get(&key).ok_or_else(|| {
                        missing(&format!(
                            "--hazard for stage {:?}, class {:?}",
                            stage.name,
                            class.name()
                        ))
                    })?;
                    let kinetics = match stage_growth.remove(&key) {
                        Some((duration, domain)) => HistoryKinetics::with_stage_linear_growth(
                            card.clone(),
                            duration,
                            domain,
                        )?,
                        None => HistoryKinetics::new(card.clone(), class.growth().clone()),
                    };
                    Ok((class.name().to_owned(), kinetics))
                })
                .collect::<Result<Vec<_>>>()?;
            HistorySegment::new(
                stage.name,
                stage.temperature,
                stage.duration,
                thermal.clone(),
                cards,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    if !stage_growth.is_empty() {
        return Err(invalid(
            "a growth card names an unknown stage or population class",
        ));
    }
    Ok(Parsed {
        population,
        segments,
        binding,
        growth_declarations,
        inventory,
    })
}
