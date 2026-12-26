//! Authored recipe → conserved thermal inventory → coupled recharge → next melt.

use super::{
    bound_pu, composition, coupled_recharge as coupled, documents,
    finite_bath_recharge as finite_bath, foam, json,
};
mod empirical;
mod weighed;

use fchem_formulation::RecipeDecl;
use fchem_formulation::recipe::weighed::WeighedLatentInput;
use fchem_rung_meso::pcm_coupled_inventory::weighed::{
    WeighedThermalInventory, WeighedThermalPoint,
};
use std::collections::BTreeMap;
use std::io::Read;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take, whole};
use bound_pu::pu::quantity;
use bound_pu::{set_once, sourced};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{
    CoreDscCard, DscBranch, FormulationSpec, IngredientId, IngredientRef, PcmLatentBudget,
    QuantityInput,
};
use fchem_rung_meso::pcm_coupled_inventory::{
    BoundCoupledRecharge, BoundFiniteBathRecharge, CoupledRecipeBinding, CoupledRecipePoint,
    PcmRecipeThermalInventory, SegmentThermalPoint,
};
use fchem_rung_meso::pcm_inventory::{AvailableMeltingCapacity, PopulationMaterialBinding};
use fchem_rung_network::digits;
use json::{interval_json, sourced_json};

use crate::domain;

pub struct PreparedRecipeCoupled {
    pub foam: foam::CompiledFoam,
    pub result: BoundCoupledRecharge,
    pub growth_declarations: BTreeMap<String, String>,
}

pub struct PreparedRecipeFiniteBath {
    pub foam: foam::CompiledFoam,
    pub result: BoundFiniteBathRecharge,
    pub growth_declarations: BTreeMap<String, String>,
}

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
    execute_with_input(arguments, &mut std::io::stdin().lock())
}
pub fn execute_with_input(arguments: &[String], stdin: &mut impl Read) -> CliOutcome {
    let result = (|| {
        design::bounded_arguments(arguments)?;
        if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
            return Ok(help_json());
        }
        match prepare_input(arguments, stdin)? {
            Prepared::Foam(prepared) => report(&prepared),
            Prepared::FiniteFoam(prepared) => report_finite_bath(&prepared),
            Prepared::Weighed(output) => Ok(output),
        }
    })();
    match result {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

enum Prepared {
    Foam(Box<PreparedRecipeCoupled>),
    FiniteFoam(Box<PreparedRecipeFiniteBath>),
    Weighed(String),
}

enum CompositionSelection {
    Direct(Rational, Rational),
    Foam,
    Segment(Rational),
}

struct ThermalSelection {
    composition: CompositionSelection,
    crystallization: Rational,
    sensible: Rational,
    source: String,
}

impl ThermalSelection {
    fn bind(
        self,
        foam: &foam::CompiledFoam,
        melting: &PcmLatentBudget<'_>,
        crystal: &PcmLatentBudget<'_>,
        specific: QuantityInput,
        binding: CoupledRecipeBinding,
    ) -> Result<PcmRecipeThermalInventory> {
        if foam.selected_dsc_j_per_g_core.is_some() {
            return Err(invalid(
                "coupled recharge cannot accept an independent --dsc-point-j-g-core",
            ));
        }
        if let CompositionSelection::Segment(coordinate) = self.composition {
            if foam.selected_composition.is_some() {
                return Err(invalid(
                    "--segment-point cannot accompany --point or --reaction-point",
                ));
            }
            return PcmRecipeThermalInventory::from_melting_segment(
                &foam.latent_segment(melting)?,
                crystal,
                specific,
                SegmentThermalPoint {
                    coordinate,
                    crystallization_enthalpy_j_per_g_core: self.crystallization,
                    sensible_heat_capacity_j_per_g_k: self.sensible,
                    source: self.source,
                },
                binding,
            );
        }
        if foam.has_joint_latent_conditioning() {
            return Err(invalid(
                "--joint-latent-segment requires --segment-point as the only composition selection",
            ));
        }
        let (escaped_co2_mass_g, capsule_core_share) = match (
            self.composition,
            foam.selected_composition,
        ) {
            (CompositionSelection::Direct(gas, share), None) => (gas, share),
            (CompositionSelection::Foam, Some(point)) => point,
            (CompositionSelection::Foam, None) => {
                return Err(missing(
                    "foam --point or --reaction-point with --thermal-point",
                ));
            }
            _ => {
                return Err(invalid(
                    "use --thermal-point instead of --physical-point with a foam --point or --reaction-point",
                ));
            }
        };
        let batch = melting.composition();
        let gas = batch.escaped_co2_mass_g();
        within("escaped CO2", escaped_co2_mass_g, gas, " g")?;
        let chosen = [capsule_core_share, self.crystallization, self.sensible];
        supported(
            chosen,
            batch.capsule_core_share(),
            crystal.card(),
            &specific,
        )?;
        let point = CoupledRecipePoint {
            escaped_co2_mass_g,
            capsule_core_share,
            crystallization_enthalpy_j_per_g_core: self.crystallization,
            sensible_heat_capacity_j_per_g_k: self.sensible,
            source: self.source,
        };
        PcmRecipeThermalInventory::from_budgets(melting, crystal, specific, point, binding)
    }
}

pub fn prepare(arguments: &[String]) -> Result<PreparedRecipeCoupled> {
    match prepare_input(arguments, &mut std::io::empty())? {
        Prepared::Foam(prepared) => Ok(*prepared),
        Prepared::FiniteFoam(_) => Err(invalid("use prepare_finite_bath for a finite receiver")),
        Prepared::Weighed(_) => Err(invalid(
            "use execute_with_input for the measured article report",
        )),
    }
}

pub fn prepare_finite_bath(arguments: &[String]) -> Result<PreparedRecipeFiniteBath> {
    match prepare_input(arguments, &mut std::io::empty())? {
        Prepared::FiniteFoam(prepared) => Ok(*prepared),
        Prepared::Foam(_) => Err(invalid(
            "finite recharge requires explicit receiver options",
        )),
        Prepared::Weighed(_) => Err(invalid(
            "use execute_with_input for the measured article report",
        )),
    }
}

fn prepare_input(arguments: &[String], stdin: &mut impl Read) -> Result<Prepared> {
    design::bounded_arguments(arguments)?;
    let mut cursor = 0;
    let mut material = None;
    let mut selection = None;
    let mut balance_point = None;
    let mut sample = None;
    let mut feed_readings = BTreeMap::new();
    let mut weighed_paths = None;
    let mut specific_capacity = None;
    let mut capacity_assumption = None;
    let mut crystal_assumption = None;
    let mut crystal_card = None;
    let mut shares = BTreeMap::new();
    let mut coupled_arguments = Vec::new();
    let mut receiver_arguments = Vec::new();
    let mut fixed_stages = false;
    // Delimiters are recognized only at option boundaries. A quoted source
    // equal to "--foam" or another flag is still an ordinary source string.
    let foam_arguments: &[String] = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--foam FOAM_ARGUMENTS or --weighed-article RECIPE WEIGHING"))?;
        cursor += 1;
        match flag.as_str() {
            "--foam" => break &arguments[cursor..],
            "--weighed-article" => {
                let files = take(arguments, &mut cursor, 2, flag)?;
                let checks = composition::checks(&arguments[cursor..])?;
                weighed_paths = Some((&files[0], &files[1], checks));
                break &[];
            }
            "--empirical" => {
                set_once(
                    &mut sample,
                    empirical::Sample::parse(arguments, &mut cursor)?,
                    flag,
                )?;
            }
            "--balance-point" => {
                set_once(
                    &mut balance_point,
                    empirical::point(arguments, &mut cursor)?,
                    flag,
                )?;
            }
            "--feed-reading" => {
                let f = take(arguments, &mut cursor, 2, flag)?;
                if feed_readings.insert(f[0].clone(), f[1].parse()?).is_some() {
                    return Err(invalid("duplicate selected feed reading"));
                }
            }
            "--population-binding" => {
                let f = take(arguments, &mut cursor, 5, flag)?;
                set_once(
                    &mut material,
                    (
                        f[0].clone(),
                        IngredientId::from_display(&f[1])?,
                        whole(&f[2], "the cycle of --population-binding")?,
                        f[3].clone(),
                        f[4].clone(),
                    ),
                    flag,
                )?;
            }
            "--physical-point" | "--thermal-point" | "--segment-point" => {
                let composition = if flag == "--physical-point" {
                    let f = take(arguments, &mut cursor, 2, flag)?;
                    CompositionSelection::Direct(f[0].parse()?, f[1].parse()?)
                } else if flag == "--segment-point" {
                    CompositionSelection::Segment(
                        take(arguments, &mut cursor, 1, flag)?[0].parse()?,
                    )
                } else {
                    CompositionSelection::Foam
                };
                let f = take(arguments, &mut cursor, 3, flag)?;
                set_once(
                    &mut selection,
                    ThermalSelection {
                        composition,
                        crystallization: f[0].parse()?,
                        sensible: f[1].parse()?,
                        source: f[2].clone(),
                    },
                    "--physical-point, --thermal-point or --segment-point",
                )?;
            }
            "--specific-sensible-capacity" => {
                let given = sourced(take(arguments, &mut cursor, 4, flag)?)?;
                per_gram(flag, given.bounds().lo())?;
                set_once(&mut specific_capacity, given, flag)?;
            }
            "--sensible-capacity-assumption" | "--crystallization-transfer" => {
                let target = if flag == "--sensible-capacity-assumption" {
                    &mut capacity_assumption
                } else {
                    &mut crystal_assumption
                };
                set_once(
                    target,
                    take(arguments, &mut cursor, 1, flag)?[0].clone(),
                    flag,
                )?;
            }
            "--crystallization-dsc" => {
                set_once(
                    &mut crystal_card,
                    foam::parse_core_dsc_for(flag, arguments, &mut cursor)?,
                    flag,
                )?;
            }
            "--melting-share" => {
                let f = take(arguments, &mut cursor, 2, flag)?;
                if shares
                    .insert(f[0].clone(), f[1].parse::<Rational>()?)
                    .is_some()
                {
                    return Err(invalid("duplicate class melting-capacity share"));
                }
            }
            "--heat-capacity-j-k" | "--crystallization-energy-j" => {
                return Err(invalid(
                    "the recipe derives total heat capacity and crystallization energy; independently authored totals cannot shadow its conserved inventory",
                ));
            }
            "--bath-capacity-j-k"
            | "--bath-initial-temperature-k"
            | "--bath-temperature-domain"
            | "--bath-assumption"
            | "--contact-stage" => {
                let count = match flag.as_str() {
                    "--bath-capacity-j-k" | "--bath-initial-temperature-k" => 4,
                    "--bath-temperature-domain" => 2,
                    "--bath-assumption" => 1,
                    _ => 9,
                };
                receiver_arguments.push(flag.clone());
                receiver_arguments.extend_from_slice(take(arguments, &mut cursor, count, flag)?);
            }
            _ => {
                let count = match flag.as_str() {
                    "--initial-temperature-k" | "--melting-onset-k" | "--relaxation-ratio" => 4,
                    "--temperature-domain" => 2,
                    "--relaxation-limit"
                    | "--thermal-assumption"
                    | "--energy-allocation"
                    | "--initial-state"
                    | "--growth" => 1,
                    "--controls" => 6,
                    "--class" => 7,
                    "--hazard" => 15,
                    "--growth-clock" => 10,
                    "--volume-rate" | "--surface-rate" | "--nucleant-rate" => 5,
                    "--stage" => 13,
                    "--class-growth" => match arguments.get(cursor + 1).map(String::as_str) {
                        Some("instantaneous") => 3,
                        Some("linear") => 8,
                        _ => {
                            return Err(invalid(
                                "class growth must explicitly name instantaneous or linear",
                            ));
                        }
                    },
                    _ => return Err(invalid(format!("unknown recipe-coupled option {flag:?}"))),
                };
                fixed_stages |= flag == "--stage";
                coupled_arguments.push(flag.clone());
                coupled_arguments.extend_from_slice(take(arguments, &mut cursor, count, flag)?);
            }
        }
    };
    let receiver = if receiver_arguments.is_empty() {
        None
    } else {
        if fixed_stages {
            return Err(invalid(
                "a finite receiver cannot mix --contact-stage with prescribed --stage bath temperatures",
            ));
        }
        Some(finite_bath::prepare_receiver(&receiver_arguments)?)
    };
    let (slot, capsule, cycle, state, transfer) =
        material.ok_or_else(|| missing("--population-binding"))?;
    let crystal = crystal_card.ok_or_else(|| missing("--crystallization-dsc"))?;
    let crystal_assumption =
        crystal_assumption.ok_or_else(|| missing("--crystallization-transfer"))?;
    let capacity_assumption =
        capacity_assumption.ok_or_else(|| missing("--sensible-capacity-assumption"))?;
    let specific = specific_capacity.ok_or_else(|| missing("--specific-sensible-capacity"))?;
    let binding = |formulation, melting: &CoreDscCard| CoupledRecipeBinding {
        melting: PopulationMaterialBinding {
            expected_formulation: formulation,
            capsule_slot: slot.clone(),
            expected_capsule: capsule,
            reference_dsc: melting.record().clone(),
            reference_scan: melting.scan().clone(),
            recharge_cycle_index: cycle,
            specimen_state: state,
            transfer_assumption: transfer,
        },
        crystallization_dsc: crystal.record().clone(),
        crystallization_scan: crystal.scan().clone(),
        crystallization_transfer_assumption: crystal_assumption,
        sensible_capacity_assumption: capacity_assumption,
        class_melting_shares: shares,
    };
    if let Some((recipe_path, weighing_path, checks)) = weighed_paths {
        if selection.is_some() {
            return Err(invalid(
                "a weighed article requires balance selections and cannot accept --physical-point, --thermal-point or --segment-point",
            ));
        }
        if sample.is_some() && (balance_point.is_some() || !feed_readings.is_empty()) {
            return Err(invalid("do not mix single and counted balance selections"));
        }
        if sample.is_none() && balance_point.is_none() {
            return Err(missing("--balance-point or --empirical"));
        }
        let (recipe, weighing) = documents::read_pair(recipe_path, weighing_path, stdin)?;
        let declaration = RecipeDecl::from_toml(&recipe).map_err(design::formulation_error)?;
        let input = WeighedLatentInput::from_toml(&declaration, &weighing)
            .map_err(design::formulation_error)?;
        same_capsules(&input.compiled, &slot, &capsule)?;
        let core_share = input.compiled.slots().get(&slot).and_then(|held| {
            let IngredientRef::PcmSubassembly {
                core_mass_fraction, ..
            } = held.ingredient()
            else {
                return None;
            };
            Some(*core_mass_fraction)
        });
        let binding = binding(input.compiled.id(), &input.card);
        let prepare = |point: WeighedThermalPoint| -> Result<_> {
            if let Some(core_share) = core_share {
                let chosen = [
                    point.capsule_core_share,
                    point.crystallization_j_per_g_core,
                    point.sensible_j_per_g_k,
                ];
                supported(chosen, core_share, &crystal, &specific)?;
            }
            let inventory = WeighedThermalInventory::select(
                &input,
                &crystal,
                &specific,
                point,
                binding.clone(),
            )
            .map_err(design::formulation_error)?;
            let prepared = coupled::prepare_with_energy_and_capacity(
                &coupled_arguments,
                inventory.crystallization_energy_j().clone(),
                inventory.sensible_capacity_j_k().clone(),
            )?;
            Ok((inventory, prepared))
        };
        if let Some(sample) = sample {
            return sample
                .run(
                    &input,
                    &recipe,
                    &weighing,
                    checks,
                    receiver.as_ref(),
                    prepare,
                )
                .map(Prepared::Weighed);
        }
        let mut point = balance_point.ok_or_else(|| missing("--balance-point"))?;
        point.indicated_feed_g = feed_readings;
        let (inventory, prepared) = prepare(point)?;
        let history = weighed::History::run(&inventory, &prepared, receiver.as_ref())?;
        return Ok(Prepared::Weighed(history.report(
            &recipe,
            &weighing,
            &inventory,
            &prepared.growth_declarations,
            checks,
        )?));
    }
    if sample.is_some() || balance_point.is_some() || !feed_readings.is_empty() {
        return Err(invalid("balance selections require --weighed-article"));
    }
    let foam = foam::compile_with_composition(foam_arguments)?;
    let selection =
        selection.ok_or_else(|| missing("--physical-point, --thermal-point or --segment-point"))?;
    let melting = foam
        .dsc_card
        .as_ref()
        .ok_or_else(|| missing("--core-dsc melting reference within --foam"))?;
    same_capsules(foam.gas.bound().formulation(), &slot, &capsule)?;
    let binding = binding(foam.gas.bound().formulation().id(), melting);
    let inventory = selection.bind(
        &foam,
        &PcmLatentBudget::from_foam(&foam.gas, &slot, melting.clone())?,
        &PcmLatentBudget::from_foam(&foam.gas, &slot, crystal)?,
        specific,
        binding,
    )?;
    let prepared = coupled::prepare_with_energy_and_capacity(
        &coupled_arguments,
        inventory.crystallization_energy_j().clone(),
        inventory.sensible_capacity_j_k().clone(),
    )?;
    let bound = inventory.couple(prepared.population)?;
    if let Some((bath, stages)) = receiver {
        let result = bound.finite_bath_recharge(&bath, &stages, prepared.controls)?;
        return Ok(Prepared::FiniteFoam(Box::new(PreparedRecipeFiniteBath {
            foam,
            result,
            growth_declarations: prepared.growth_declarations,
        })));
    }
    let result = bound.coupled_recharge(&prepared.stages, prepared.controls)?;
    Ok(Prepared::Foam(Box::new(PreparedRecipeCoupled {
        foam,
        result,
        growth_declarations: prepared.growth_declarations,
    })))
}

/// The capsules that the population belongs to have to be those of the recipe.
fn same_capsules(recipe: &FormulationSpec, slot: &str, named: &IngredientId) -> Result<()> {
    let capsules = |held: &IngredientRef| matches!(held, IngredientRef::PcmSubassembly { .. });
    let held = match recipe.slots().get(slot).map(|held| held.ingredient()) {
        Some(held) if capsules(held) => held.id(),
        _ => {
            let right = recipe
                .slots()
                .iter()
                .find(|(_, held)| capsules(held.ingredient()));
            // A recipe without capsules is refused later, with its own reason.
            return right.map_or(Ok(()), |(name, _)| {
                Err(domain(
                    format!(
                        "--population-binding: {slot:?} holds no capsules in the recipe, but {name:?} does"
                    ),
                    "Name the slot that holds the capsules, and the id of its ingredient.",
                ))
            });
        }
    };
    if held == *named {
        return Ok(());
    }
    Err(domain(
        format!(
            "--population-binding names {}, but {slot:?} in the recipe is {}",
            named.display(),
            held.display()
        ),
        "The id changes with the core, the shell, the core share and the datasheet of the capsules. Check which of them changed since you noted it. If this is the recipe you mean, use the id from the message.",
    ))
}

/// The chosen core share, heat of crystallization and specific heat have to fit the recipe and the scan.
fn supported(
    [share, heat, sensible]: [Rational; 3],
    core_share: RationalInterval,
    crystal: &CoreDscCard,
    specific: &QuantityInput,
) -> Result<()> {
    let scan = crystal.enthalpy_j_per_g_core().bounds();
    within("core share", share, core_share, "")?;
    within("heat of crystallization", heat, scan, " J/g")?;
    within("specific heat", sensible, specific.bounds(), " J/(g K)")
}

/// Refuse a chosen value outside the range that the recipe or a scan leaves for it. The ends are rounded inwards, so that
/// every value the message offers is accepted.
fn within(what: &str, chosen: Rational, range: RationalInterval, unit: &str) -> Result<()> {
    if range.contains(chosen) {
        return Ok(());
    }
    let end = |value: Rational, side: i128| -> Result<Rational> {
        let parts = value.checked_mul(Rational::integer(10_000))?;
        let whole = side * (side * parts.numerator()).div_euclid(parts.denominator());
        Rational::new(whole, 10_000)
    };
    let (mut least, mut most) = (end(range.lo(), -1)?, end(range.hi(), 1)?);
    if least >= most {
        (least, most) = (range.lo(), range.hi());
    }
    let [chosen, least, most] = [chosen, least, most].map(digits);
    Err(domain(
        format!("the chosen {what}, {chosen}{unit}, is outside its range, {least} to {most}{unit}"),
        "Choose a value inside the range. The recipe file, the share of CO2 that stays and the scans set these ranges; nothing is chosen for you.",
    ))
}

/// Ask when a specific heat is above 50 J/(g K), which is most often in J/(kg K). No material stores that much.
fn per_gram(flag: &str, least: Rational) -> Result<()> {
    if least > Rational::integer(50) {
        let per_gram = digits(least.checked_div(Rational::integer(1000))?);
        let least = digits(least);
        return Err(domain(
            format!("{flag}: {least} J/(g K) is above the 50 J/(g K) input limit"),
            &format!(
                "If the source gives J/(kg K), divide by 1000. {least} J/(kg K) is {per_gram} J/(g K)."
            ),
        ));
    }
    Ok(())
}

fn dsc_json(card: &CoreDscCard) -> Result<String> {
    Ok(format!(
        r#"{{"core":{},"document_blake3":{},"revision":{},"declared_tier":{},"enthalpy":{},"branch":{},"scan_rate_k_per_min":{},"cycle_index":{},"thermal_history":{}}}"#,
        design::ingredient_json(card.core())?,
        string(&card.record().doc_hash().to_hex()),
        string(card.record().revision()),
        string(card.record().tier().display_name()),
        sourced_json(card.enthalpy_j_per_g_core(), "J/g-core"),
        string(match card.scan().branch {
            DscBranch::Melting => "melting",
            DscBranch::Crystallization => "crystallization",
        }),
        string(&card.scan().scan_rate_k_per_min.to_string()),
        card.scan().cycle_index,
        string(&card.scan().thermal_history),
    ))
}
fn capacity_json(capacity: &AvailableMeltingCapacity) -> String {
    format!(
        r#"{{"available_total":{},"available_per_final_mass":{},"unrecharged_total":{},"unrecharged_per_final_mass":{},"capacity_balance_residual":{}}}"#,
        interval_json(capacity.available_total_j, "J"),
        interval_json(capacity.available_j_per_final_g, "J/g-final-article"),
        interval_json(capacity.unrecharged_total_j, "J"),
        interval_json(capacity.unrecharged_j_per_final_g, "J/g-final-article"),
        interval_json(capacity.capacity_balance_residual_j, "J"),
    )
}
fn shares_json(shares: &BTreeMap<String, Rational>) -> String {
    shares
        .iter()
        .map(|(name, share)| {
            format!(
                r#"{{"name":{},"melting_capacity_share":{}}}"#,
                string(name),
                string(&share.to_string()),
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}
fn stages_json(
    trajectory: &fchem_rung_meso::pcm_coupled::CoupledRecharge,
    capacities: &[AvailableMeltingCapacity],
) -> String {
    capacity_stages_json(trajectory.traces(), capacities)
}
fn capacity_stages_json<'a>(
    traces: impl IntoIterator<Item = &'a fchem_rung_meso::pcm_coupled::CoupledTrace>,
    capacities: &[AvailableMeltingCapacity],
) -> String {
    traces
        .into_iter()
        .zip(capacities)
        .map(|(trace, capacity)| {
            format!(
                r#"{{"label":{},"elapsed_s":{},"next_melt_capacity":{}}}"#,
                string(&trace.label),
                string(&trace.elapsed_s.to_string()),
                capacity_json(capacity),
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}
pub fn report(prepared: &PreparedRecipeCoupled) -> Result<String> {
    let result = &prepared.result;
    report_foam_history(
        &prepared.foam,
        result.bound().inventory(),
        "fchem.recipe-coupled-recharge.v1",
        "coupled",
        coupled::report(result.recharge(), &prepared.growth_declarations),
        stages_json(result.recharge(), result.capacities()),
        result.final_capacity(),
    )
}
pub fn report_finite_bath(prepared: &PreparedRecipeFiniteBath) -> Result<String> {
    let result = &prepared.result;
    report_foam_history(
        &prepared.foam,
        result.bound().inventory(),
        "fchem.recipe-finite-bath-recharge.v1",
        "finite_bath",
        finite_bath::report(result.recharge(), &prepared.growth_declarations),
        capacity_stages_json(
            result
                .recharge()
                .traces()
                .iter()
                .map(|trace| &trace.specimen),
            result.capacities(),
        ),
        result.final_capacity(),
    )
}
fn report_foam_history(
    foam: &foam::CompiledFoam,
    inventory: &PcmRecipeThermalInventory,
    schema: &str,
    history_field: &str,
    thermal: String,
    capacities: String,
    final_capacity: &AvailableMeltingCapacity,
) -> Result<String> {
    let binding = inventory.binding();
    let point = inventory.point();
    let material = &binding.melting;
    let masses = inventory.realization();
    let full = inventory.selected_melting_budget();
    let (segment, scope) = match inventory.melting_selection() {
        Some(selection) => (
            format!(
                r#""melting_segment":{{"source":{},"coordinate":"{}","enthalpy_j_per_g_core":"{}"}},"#,
                string(&selection.source),
                selection.coordinate,
                selection.enthalpy_j_per_g_core
            ),
            "capacity intervals reflect arithmetic rounding at one selected melting heat and numerical class fractions",
        ),
        None => (
            String::new(),
            "capacity intervals retain melting DSC support and arithmetic rounding conditional on numerical class fractions",
        ),
    };
    let shares = shares_json(&binding.class_melting_shares);
    Ok(format!(
        concat!(
            r#"{{"schema":{},"ok":true,"authority":"unadmitted","admitted":false,"model_status":"Estimated","grants":[],"source_documents_verified":false,"#,
            r#""scope":"conditional selected recipe realization with common-temperature population feedback and separately allocated next-melt capacity","foam":{},"#,
            r#""binding":{{"formulation_id":{},"capsule_slot":{},"capsule_id":{},"recharge_cycle_index":{},"specimen_state":{},"melting_transfer":{},"crystallization_transfer":{},"sensible_capacity_assumption":{},"class_melting_shares":[{}]}},"#,
            r#""melting_dsc":{},"crystallization_dsc":{},"specific_sensible_capacity":{},"#,
            r#""selected_realization":{{{}"source":{},"original_supports_retained":true,"uncertainty_propagated_through_thermal_history":false,"escaped_co2_mass_g":{},"capsule_core_share":{},"crystallization_enthalpy_j_per_g_core":{},"specific_sensible_capacity_j_per_g_k":{},"final_mass_g":{},"core_mass_g":{},"shell_mass_g":{},"matrix_mass_g":{}}},"#,
            r#""thermal_inventory":{{"crystallization_energy":{},"sensible_capacity":{},"selected_full_melting_capacity":{},"selected_full_melting_per_final_mass":{},"original_full_melting_capacity":{},"original_full_crystallization_energy":{}}},"#,
            r#"{}:{},"stage_capacities":[{}],"final_next_melt_capacity":{},"#,
            r#""numerical_scope":"{}; they are not global numerical or physical uncertainty enclosures","#,
            r#""capsule_state":{{"intact_shell_number_fraction":{{"lo":"0","hi":"1"}},"intact_shell_core_mass_fraction":{{"lo":"0","hi":"1"}},"integrity_status":"unidentified","conserved_core_is_a_model_assumption":true}},"#,
            r#""scope_limits":{{"remelting":false,"leakage_or_damage":false,"internal_temperature_gradients":false,"phase_identification":false,"cycling_durability_prediction":false,"validated_product_prediction":false}}}}"#
        ),
        string(schema),
        foam.output,
        string(&material.expected_formulation.display()),
        string(&material.capsule_slot),
        string(&material.expected_capsule.display()),
        material.recharge_cycle_index,
        string(&material.specimen_state),
        string(&material.transfer_assumption),
        string(&binding.crystallization_transfer_assumption),
        string(&binding.sensible_capacity_assumption),
        shares,
        dsc_json(inventory.melting_card())?,
        dsc_json(inventory.crystallization_card())?,
        sourced_json(inventory.specific_sensible_capacity_j_per_g_k(), "J/(g K)"),
        segment,
        string(&point.source),
        string(&point.escaped_co2_mass_g.to_string()),
        string(&point.capsule_core_share.to_string()),
        string(&point.crystallization_enthalpy_j_per_g_core.to_string()),
        string(&point.sensible_heat_capacity_j_per_g_k.to_string()),
        string(&masses.final_mass_g.to_string()),
        string(&masses.core_mass_g.to_string()),
        string(&masses.shell_mass_g.to_string()),
        string(&masses.matrix_mass_g.to_string()),
        sourced_json(inventory.crystallization_energy_j(), "J"),
        sourced_json(inventory.sensible_capacity_j_k(), "J/K"),
        quantity(full.total_batch_j, "J"),
        quantity(full.per_final_g_j, "J/g-final-article"),
        quantity(inventory.original_melting_budget().total_batch_j, "J"),
        quantity(
            inventory.original_crystallization_budget().total_batch_j,
            "J"
        ),
        string(history_field),
        thermal,
        capacities,
        capacity_json(final_capacity),
        scope,
    ))
}
fn help_json() -> String {
    format!(r#"{{"schema":"fchem.recipe-coupled-recharge.help.v1","ok":true,"options":{},"notes":{},"coupled":{},"foam":{}}}"#,
        strings([
            "--population-binding CAPSULE_SLOT EXPECTED_CAPSULE_ID RECHARGE_CYCLE SPECIMEN_STATE MELTING_TRANSFER_ASSUMPTION",
            "--crystallization-dsc BASIS ENTHALPY_LOW ENTHALPY_HIGH SOURCE REVISION DOC_BLAKE3 TIER crystallization SCAN_K_PER_MIN CYCLE HISTORY CORE_COMPONENT (same grammar as foam --core-dsc)",
            "--crystallization-transfer ASSUMPTION",
            "--specific-sensible-capacity LOW HIGH KIND SOURCE (J/(g K), sensible only, whole final article)",
            "--sensible-capacity-assumption ASSUMPTION (whole final article and complete queried temperature domain)",
            "--physical-point ESCAPED_CO2_G CORE_SHARE CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE (explicit conditional selections within original supports)",
            "--thermal-point CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE (uses the foam --point or --reaction-point composition)",
            "--segment-point T CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE (T in [0,1] jointly selects gas loss, core share and melting heat on the foam --joint-latent-segment)",
            "--weighed-article RECIPE WEIGHING [--check-command] [--check-co2] (final arguments, one file may use - for stdin)",
            "--check-co2 requires [pu] and bounds loss beyond water-derived CO2 across the batch and at each selected weighing. Zero is inconclusive.",
            "--check-command tests exact agreement with all programmed feed masses anywhere in the weighing support. The thermal history still uses --balance-point.",
            "--balance-point SCALE OFFSET_G INDICATED_ARTICLE_G CORE_SHARE CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE (with --weighed-article)",
            "--feed-reading SLOT INDICATED_G (one per dispensed slot, with --balance-point)",
            "--empirical SOURCE (--count N --balance-point ... --feed-reading ...)+ (1 to 64 complete labelled selections for --weighed-article)",
            "--melting-share CLASS EXACT_SHARE (every coupled class, independent of exotherm shares, sum exactly to one)",
            "--bath-capacity-j-k LO HI KIND SOURCE, --bath-initial-temperature-k LO HI KIND SOURCE, --bath-temperature-domain MIN_K MAX_K, --bath-assumption TEXT (together select a retained finite receiver)",
            "--contact-stage LABEL DURATION_LO DURATION_HI KIND SOURCE G_LO G_HI KIND SOURCE (finite receiver only; cannot mix with --stage)",
            "Coupled options before --foam, excluding --crystallization-energy-j and --heat-capacity-j-k, which are derived from the recipe",
            "--foam FOAM_ARGUMENTS --bound-pu --recipe FILE RECIPE_BINDING_ARGUMENTS (include separate --core-dsc melting reference)",
        ].into_iter()),
        strings([
            "No default material, temperature, kinetics, physical point or numerical controls.",
            "Original recipe, gas, DSC and sensible capacity supports remain beside the explicit selected realization.",
            "Use exactly one composition source. Only --segment-point accepts --joint-latent-segment. No independent --dsc-point-j-g-core is allowed.",
            "Full exotherm is selected core mass times crystallization DSC heat; sensible capacity is selected final mass times selected sensible specific capacity.",
            "The complete original class set persists across bath boundaries; class melting allocation is separately declared.",
            "Counted observations share one MAX_WORK allowance. Stage means weight whole trajectories by occurrence count and describe only the declared sample.",
            "Finite-receiver histories preserve both temperatures and separate energy ledgers. Each counted article is an independent run from the same declared receiver initial condition, not multiple articles sharing one receiver.",
            "All predictions remain Estimated and unadmitted. DSC declarations do not establish capsule integrity, phase identity or cycling durability.",
        ].into_iter()),
        coupled::execute(&["--help".into()]).output,
        foam::help_json(),
    )
}
