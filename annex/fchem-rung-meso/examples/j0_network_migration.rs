#![forbid(unsafe_code)]

//! A complete illustrative recipe -> network -> assumed mobile-bin -> sink control.
//! The conversion support and ideal film geometry are explicit synthetic
//! premises; the recipe's recorded processing route is retained, not simulated.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
mod bound_pu;
#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/recipe/report.rs"]
mod recipe_report;

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, formulation_error, string, strings, take};
use bound_pu::pu::{origin, quantity};
use bound_pu::set_once;
use fchem_claim::slot::{
    AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame, SlotSemantics,
};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::recipe::{AmountDecl, BoundRecipePu, RecipePuContext};
use fchem_formulation::{FormulationId, QuantityInput, RecipeDecl};
use fchem_rung_meso::migration::network::{NetworkMobileAssignment, NetworkMobileInventory};
use fchem_rung_meso::migration::{
    AccumulationResult, ConstantDiffusion, Face, FixedDomain, SinkExperiment, SinkModel, accumulate,
};
use fchem_rung_network::bound::{
    FunctionalityProfile, NetworkBinding, WaterNetworkModel, compile_bound_network,
};
use fchem_rung_network::solve;

const RECIPE_PATH: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
const RECIPE: &str =
    include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
const STATE: &str = "illustrative selected conversion support with no subsequent reaction";
const INVENTORY_SOURCE: &str =
    "recipe-bound network precursor masses with explicit independent transport-bin assumptions";

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::NetworkDomain,
        reason,
        "Use --time with nonnegative exact seconds, --batch-scale with a positive exact factor and --model early-time|finite-slab. This command runs its named illustrative fixture; use migration for explicit inventories.",
    )
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: help_json(),
            exit_code: 0,
        };
    }
    match prepare(arguments).and_then(|prepared| report(arguments, &prepared)) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

pub struct PreparedMigration {
    pub original_formulation_id: FormulationId,
    pub original_recipe_report: String,
    pub batch_scale: Rational,
    pub recipe: BoundRecipePu,
    pub bridge: NetworkMobileInventory,
    pub result: AccumulationResult,
}

fn diffusion(value: Rational, source: String) -> Result<ConstantDiffusion> {
    let spec = DiffusionSpec::new(
        DiffusionKind::FickMutual,
        FluxFrame::Polymer,
        ConcentrationBasis::MassPerCurrentVolume,
        ["T", "c", "state"]
            .into_iter()
            .map(|axis| AxisId::new(axis).expect("fixed valid diffusion axis"))
            .collect(),
    )
    .map_err(|error| invalid(error.reason))?;
    ConstantDiffusion::new(
        spec,
        QuantityInput::illustrative(RationalInterval::point(value), &source)?,
        RationalInterval::new(Rational::integer(290), Rational::integer(310))?,
        RationalInterval::new(Rational::ZERO, Rational::integer(10000))?,
        STATE.into(),
        "synthetic constant mutual-D support through the complete depletion range; no empirical admission".into(),
    )
}

/// All chemistry comes from the embedded strict recipe. Scaling explicitly
/// changes its gram commands and recompiles the from-index dose before binding.
pub fn prepare(arguments: &[String]) -> Result<PreparedMigration> {
    design::bounded_arguments(arguments)?;
    let mut time = None;
    let mut scale = None;
    let mut model = None;
    let mut cursor = 0;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        if flag == "--model" {
            let value = &take(arguments, &mut cursor, 1, flag)?[0];
            let selected = match value.as_str() {
                "early-time" => SinkModel::EarlyTime {
                    max_fourier_number: Rational::new(1, 100)?,
                },
                "finite-slab" => SinkModel::FiniteSlab,
                _ => return Err(invalid("--model must be early-time or finite-slab")),
            };
            set_once(&mut model, selected, flag)?;
            continue;
        }
        let target = match flag.as_str() {
            "--time" => &mut time,
            "--batch-scale" => &mut scale,
            _ => return Err(invalid(format!("unknown J0 migration option {flag:?}"))),
        };
        set_once(
            target,
            take(arguments, &mut cursor, 1, flag)?[0].parse::<Rational>()?,
            flag,
        )?;
    }
    let time = time.unwrap_or(Rational::integer(1000));
    let scale = scale.unwrap_or(Rational::ONE);
    if time < Rational::ZERO || scale <= Rational::ZERO {
        return Err(invalid("time must be nonnegative and batch scale positive"));
    }

    let original = RecipeDecl::from_toml(RECIPE).map_err(formulation_error)?;
    let original_compiled = original.compile().map_err(formulation_error)?;
    let original_formulation_id = original_compiled.spec.id();
    let original_recipe_report = recipe_report::compiled(RECIPE, &original, &original_compiled);
    let mut scaled = original;
    for slot in &mut scaled.slots {
        if let AmountDecl::Exact(amount) = &mut slot.amount {
            *amount = amount.checked_mul(scale)?;
        }
    }
    for total in scaled.declared_totals.values_mut() {
        *total = total.checked_mul(scale)?;
    }
    let recipe = scaled
        .bind_pu(&RecipePuContext {
            batch_mass_g: None,
            residual_water_g: QuantityInput::illustrative(
                RationalInterval::point(Rational::ZERO),
                "zero additional residual moisture; the recipe's explicit water charge is retained",
            )?,
            inactive: ["solvent", "catalyst"]
                .into_iter()
                .map(|name| {
                    (
                        name.into(),
                        "no participating sites in this illustrative network model".into(),
                    )
                })
                .collect(),
        })
        .map_err(formulation_error)?;
    let functionality = [("polyester_diol", 2), ("triol", 3), ("hdi_trimer", 3)]
        .into_iter()
        .map(|(name, functionality)| {
            Ok((
                name.into(),
                FunctionalityProfile::uniform(
                    functionality,
                    format!("illustrative uniform functionality {functionality} for {name}"),
                )?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    let selected_equivalents = [
        ("polyester_diol", "32/229"),
        ("triol", "660/11221"),
        ("hdi_trimer", "2074197/9626015"),
    ]
    .into_iter()
    .map(|(name, value)| Ok((name.into(), value.parse::<Rational>()?.checked_mul(scale)?)))
    .collect::<Result<BTreeMap<_, _>>>()?;
    let network = compile_bound_network(
        recipe.bound(),
        &NetworkBinding {
            functionality,
            selected_equivalents,
            residual_water_by_slot_g: BTreeMap::new(),
            water_model: Some(WaterNetworkModel::BifunctionalLinker),
            conversion_a: QuantityInput::illustrative(
                RationalInterval::new(Rational::new(19, 20)?, Rational::ONE)?,
                "illustrative conversion support [0.95, 1] selected independently of the recorded process route",
            )?,
        },
    )?;
    let solution = solve(network.input())?;
    let assignments = solution
        .species_sol()
        .keys()
        .enumerate()
        .map(|(index, name)| {
            // This alternating synthetic assignment intentionally makes equal
            // precursor masses with different D produce different accumulation.
            let denominator = if index % 2 == 0 {
                10_000_000_000_000
            } else {
                1_000_000_000_000_000
            };
            Ok((
                name.clone(),
                NetworkMobileAssignment::new(
                    format!("assumed-mobile-{name}"),
                    diffusion(
                        Rational::new(1, denominator)?,
                        format!("synthetic mutual diffusivity for precursor attribution {name}"),
                    )?,
                    format!("precursor mass attributed to {name} is treated as one independent transport bin; soluble molecular fragments are not identified"),
                    "no reaction or stoichiometric binding after this selected control state",
                )?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    let film_mass = recipe.batch_mass_g().checked_div(Rational::integer(1000))?;
    let bridge = NetworkMobileInventory::from_network(
        &network,
        &solution,
        film_mass,
        assignments,
        vec![],
        INVENTORY_SOURCE,
    )?;
    let experiment = SinkExperiment::with_model(
        scale,
        Rational::new(1, 1000)?,
        Rational::integer(300),
        STATE.into(),
        Face::Top,
        model.unwrap_or(SinkModel::EarlyTime { max_fourier_number: Rational::new(1, 100)? }),
        FixedDomain::new(
            Rational::ONE,
            RationalInterval::point(Rational::ONE),
            Rational::ZERO,
            "fixed nonswelling control; full charged batch retained without drying or gas loss".into(),
        )?,
        "one perfect top-surface sink; 1 mm synthetic film; reference area 1 m^2 scales with the batch".into(),
    )?;
    let result = accumulate(bridge.inventory(), &experiment, time)?;
    Ok(PreparedMigration {
        original_formulation_id,
        original_recipe_report,
        batch_scale: scale,
        recipe,
        bridge,
        result,
    })
}

fn exact(value: Rational, unit: &str) -> String {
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

fn input(value: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(value.bounds(), unit),
        string(origin(value.kind())),
        string(value.source()),
    )
}

fn exact_map(values: &BTreeMap<String, Rational>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(name, value)| format!("{}:{}", string(name), string(&value.to_string())))
            .collect::<Vec<_>>()
            .join(","),
    )
}

fn report(arguments: &[String], prepared: &PreparedMigration) -> Result<String> {
    let bridge = &prepared.bridge;
    let bound = bridge.bound();
    let solution = bridge.solution();
    let inventory = bridge.inventory();
    let result = &prepared.result;
    let experiment = result.experiment();
    let profiles = bound
        .binding()
        .functionality
        .iter()
        .map(|(name, profile)| {
            format!(
                r#"{}:{{"uniform_functionality":{},"source":{}}}"#,
                string(name),
                string(&profile.number_average().to_string()),
                string(profile.source()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let populations = bound.input().a().iter().map(|species| ("A", species))
        .chain(bound.input().b().iter().map(|species| ("B", species)))
        .map(|(side, species)| {
            let assignment = &bridge.assignments()[species.name()];
            let diffusion = assignment.diffusion();
            let mobile = inventory.species().iter().find(|bin| bin.id() == assignment.bin_id());
            let transport = result.species().iter().find(|row| row.id() == assignment.bin_id());
            let transport_json = transport.map(|row| format!(
                r#"{{"fraction_transferred":{},"transferred_mass":{},"remaining_mobile_bulk_mass":{},"accumulation_kg_m2":{},"fourier_number":{}}}"#,
                interval(row.fraction_transferred(), "1"),
                interval(row.transferred_mass_kg(), "kg"),
                interval(row.bulk_mass_kg(), "kg"),
                interval(row.accumulation_kg_m2(), "kg/m^2"),
                interval(row.fourier_number(), "1"),
            )).unwrap_or_else(|| "null".into());
            format!(
                concat!(
                    r#"{{"precursor":{},"slot":{},"side":{},"functionality":{},"amount":{},"precursor_mass":{},"sol_share":{},"#,
                    r#""mobile_bin":{{"id":{},"declared_mass":{},"feasible_mass":{},"fragment_assumption":{},"nonreacting_source":{},"#,
                    r#""diffusion":{{"semantics":{},"value":{},"temperature_support":{},"concentration_support":{},"state":{},"support_source":{}}}}},"transport":{}}}"#
                ),
                string(species.name()),
                bound.species_slots().get(species.name()).map_or_else(|| "null".into(), |slot| string(slot)),
                string(side),
                species.functionality(),
                exact(species.amount_mol(), "mol"),
                exact(species.mass_g(), "g"),
                interval(solution.species_sol()[species.name()].sol_fraction(), "1"),
                string(assignment.bin_id()),
                mobile.map_or_else(|| "null".into(), |bin| quantity(bin.declared_bulk_mass_kg(), "kg")),
                mobile.map_or_else(|| "null".into(), |bin| quantity(bin.bulk_mass_kg(), "kg")),
                string(assignment.fragment_assumption()),
                string(assignment.nonreacting_source()),
                string(&SlotSemantics::Diffusion(diffusion.spec().clone()).to_text()),
                input(diffusion.d_m2_s(), "m^2/s"),
                quantity(diffusion.valid_temperature_k(), "K"),
                quantity(diffusion.valid_concentration_kg_m3(), "kg/m^3"),
                string(diffusion.state()),
                string(diffusion.source()),
                transport_json,
            )
        }).collect::<Vec<_>>().join(",");
    let retained_nonparticipating = prepared
        .recipe
        .batch_mass_g()
        .checked_sub(solution.total_mass_g())?
        .checked_div(Rational::integer(1000))?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.j0-network-migration.v1","ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"#,
            r#""scope":"illustrative recipe-to-migration control with conversion support [0.95, 1]","arguments":{},"#,
            r#""fixture":{{"recipe_path":{},"original_formulation_id":{},"original_recipe":{}}},"#,
            r#""physical_binding":{{"batch_scale":{},"scale_operation":"multiply every exact gram charge and declared total, then recompile the from-index dose","#,
            r#""formulation_id":{},"recipe":{},"route":{},"route_executed":false,"batch_mass":{},"film_mass":{},"retained_nonparticipating_mass":{},"#,
            r#""mass_assumption":"full charged batch retained; no evaporation, gas loss or drying; excluded solvent and catalyst remain in the film but are not mobile sources in this control", "#,
            r#""additional_residual_water":{},"isocyanate_dose":{},"achieved_index":{}}},"#,
            r#""network":{{"conversion_a":{},"water_model":"bifunctional-linker","precursor_total_mass":{},"excluded_feed_mass_g":{}, "#,
            r#""selected_equivalents":{},"functionality_profiles":{{{}}},"sol_fraction":{},"inventory_source":{},"correlation_status":{},"#,
            r#""chemical_sol_mass":{},"chemical_sol_fraction_of_full_film":{},"populations":[{}]}},"#,
            r#""transport":{{"model":{},"law":{},"area":{},"thickness":{},"temperature":{},"time":{},"state":{},"face":"top","#,
            r#""source":{},"max_fourier_number":{},"early_time_premise":{},"finite_slab_tail_enclosed":{},"early_time_error_certificate":false,"#,
            r#""fixed_domain":{{"initial_j":{},"j_support":{},"max_relative_strain":{},"kinematic_relative_error_floor":{},"source":{}}},"#,
            r#""transferred_mass":{},"remaining_mobile_bulk_mass":{},"accumulation_kg_m2":{},"underidentified":{},"assay_recommendation":{},"#,
            r#""scope_limits":{},"product_prediction":false,"tack_verdict":false}}}}"#
        ),
        strings(arguments.iter().map(String::as_str)),
        string(RECIPE_PATH),
        string(&prepared.original_formulation_id.display()),
        prepared.original_recipe_report,
        exact(prepared.batch_scale, "1"),
        string(&prepared.recipe.compiled().spec.id().display()),
        design::recipe_json(&prepared.recipe.compiled().spec)?,
        prepared.recipe.compiled().route.as_ref().map(recipe_report::process_route).unwrap_or_else(|| "null".into()),
        exact(prepared.recipe.batch_mass_g(), "g"),
        exact(inventory.film_mass_kg(), "kg"),
        exact(retained_nonparticipating, "kg"),
        input(bound.pu().binding().residual_water_g.as_ref().expect("fixture has explicit residual water"), "g"),
        exact(bound.pu().supplied_isocyanate_mass_g(), "g"),
        quantity(bound.pu().supplied_index(), "index"),
        input(bound.input().conversion_a(), "1"),
        exact(solution.total_mass_g(), "g"),
        exact_map(bound.excluded_mass_g()),
        exact_map(bound.selected_equivalents()),
        profiles,
        interval(solution.sol_fraction(), "1"),
        string(inventory.source()),
        string(bridge.correlation_status()),
        quantity(inventory.chemical_sol_mass_kg(), "kg"),
        quantity(inventory.chemical_sol_fraction()?, "1"),
        populations,
        string(experiment.model().name()),
        string(experiment.model().law()),
        exact(experiment.area_m2(), "m^2"),
        exact(experiment.thickness_m(), "m"),
        exact(experiment.temperature_k(), "K"),
        exact(result.time_s(), "s"),
        string(experiment.state()),
        string(experiment.source()),
        interval(result.max_fourier_number(), "1"),
        experiment.max_fourier_number().map(|value| exact(value, "1")).unwrap_or_else(|| "null".into()),
        experiment.model() == SinkModel::FiniteSlab,
        exact(experiment.kinematics().initial_j(), "1"),
        quantity(experiment.kinematics().j_support(), "1"),
        exact(experiment.kinematics().max_relative_strain(), "1"),
        exact(result.kinematic_relative_error_bound(), "1"),
        string(experiment.kinematics().source()),
        interval(result.transferred_mass_kg(), "kg"),
        interval(result.bulk_mass_kg(), "kg"),
        interval(result.accumulation_kg_m2(), "kg/m^2"),
        result.is_underidentified(),
        result.assay_recommendation().map(string).unwrap_or_else(|| "null".into()),
        strings([
            "the process route is retained but is not used to infer conversion",
            "precursor attribution is not a molecular fragment-size distribution",
            "network correlation is relaxed to precursor boxes plus the shared chemical-sol total",
            match experiment.model() {
                SinkModel::EarlyTime { .. } => "the early-time cutoff is a premise, not a certified finite-film error",
                SinkModel::FiniteSlab => "finite-slab numerical tails are enclosed; empirical model discrepancy remains unassessed",
            },
            "the full film mass includes excluded solvent and catalyst, whose mobility is not modeled",
            "no reaction, external influx, partitioning, evaporation or moving-domain evolution",
        ].into_iter()),
    ))
}

fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.j0-network-migration.help.v1","ok":true,"usage":{},"fixture":{},"notes":{}}}"#,
        strings(["--time SECONDS (default 1000)", "--batch-scale FACTOR (default 1)", "--model early-time|finite-slab (default early-time)", "--help"].into_iter()),
        string(RECIPE_PATH),
        strings([
            "Runs a fixed illustrative coating recipe, conversion support [0.95, 1] and explicit assumed transport bins.",
            "Batch scaling recompiles every gram charge and the from-index dose, and scales film area by the same factor; thickness stays 1 mm.",
            "Uniform batch scaling preserves the formulation identity; the exact gram commands and physical masses remain explicit in the report.",
            "The recipe route is retained without being simulated; all diffusivities and transport assumptions are illustrative and unadmitted.",
            "Use the migration example to supply an independent species inventory and complete support declarations.",
        ].into_iter()),
    )
}
