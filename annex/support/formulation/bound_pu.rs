#![forbid(unsafe_code)]

//! Evaluate a design against independently pinned PU properties.
//! Reuse the design grammar and PU conversion receipt schema.

#[allow(dead_code)]
#[path = "design.rs"]
pub(crate) mod design;
#[allow(dead_code)]
#[path = "pu.rs"]
pub(crate) mod pu;

#[path = "recipe.rs"]
pub(crate) mod recipe_file;

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use design::{CliOutcome, invalid, missing, string, strings, take};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::FormulationId;
use fchem_formulation::pu::bound::{BoundPuBalance, PuBinding, compile_bound_pu};
use fchem_formulation::{
    AcidConvention, AcidNumber, EquivalentWeight, IsocyanateIndex, NcoContent, OhNumber,
    QuantityInput,
};

fn main() -> ExitCode {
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

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let input = compile_input(arguments)?;
    Ok(balance_json(&input.bound, input.design_record))
}

pub(crate) enum InputRoute {
    Declared(design::DeclaredRoute),
    Recipe(Option<fchem_formulation::ProcessRoute>),
}

/// One bound calculation shared by the PU, network and foam command paths.
pub(crate) struct CompiledInput {
    pub bound: BoundPuBalance,
    pub design_record: String,
    pub route: InputRoute,
}

pub(crate) fn compile_input(arguments: &[String]) -> Result<CompiledInput> {
    design::bounded_arguments(arguments)?;
    // This is a mode selector at the start of the binding tail. A source value
    // named `--recipe` elsewhere remains a value, never a second parser trigger.
    if arguments.first().is_some_and(|value| value == "--recipe") {
        return recipe_file::compile(arguments);
    }
    let (batch_mass, binding, design_arguments) = parse_binding(arguments)?;
    let (recipe, route) = design::parse(design_arguments)?;
    let design_record = design::design_json(design_arguments, &recipe, &route)?;
    Ok(CompiledInput {
        bound: compile_bound_pu(&recipe, batch_mass, &binding)?,
        design_record,
        route: InputRoute::Declared(route),
    })
}

/// Read the delimiter at an option boundary. A source or slot named "--design"
/// is still consumed as a value, and the design grammar owns its entire tail.
pub(crate) fn parse_binding(arguments: &[String]) -> Result<(Rational, PuBinding, &[String])> {
    let mut cursor = 0;
    let mut expected = None;
    let mut batch = None;
    let mut nco = None;
    let mut index = None;
    let mut acid_convention = None;
    let mut residual = None;
    let mut hydroxyl = BTreeMap::new();
    let mut active_h = BTreeMap::new();
    let mut acids = BTreeMap::new();
    let mut inactive = BTreeMap::new();
    let mut accounted = BTreeSet::new();
    let design_arguments = loop {
        let flag = arguments
            .get(cursor)
            .ok_or_else(|| missing("--design DESIGN_ARGUMENTS"))?;
        cursor += 1;
        match flag.as_str() {
            "--design" => break &arguments[cursor..],
            "--expect-formulation" | "--batch-g" | "--index" | "--acid-convention" => {
                let value = &take(arguments, &mut cursor, 1, flag)?[0];
                match flag.as_str() {
                    "--expect-formulation" => {
                        set_once(&mut expected, FormulationId::from_display(value)?, flag)?
                    }
                    "--batch-g" => set_once(&mut batch, value.parse()?, flag)?,
                    "--index" => set_once(&mut index, IsocyanateIndex::new(value.parse()?)?, flag)?,
                    _ => {
                        let convention = match value.as_str() {
                            "count" => AcidConvention::CountActiveHydrogen,
                            "exclude" => AcidConvention::ExcludeDeclared,
                            _ => return Err(invalid("--acid-convention must be count or exclude")),
                        };
                        set_once(&mut acid_convention, convention, flag)?;
                    }
                }
            }
            "--residual-water-g" => {
                let values = take(arguments, &mut cursor, 4, flag)?;
                set_once(&mut residual, sourced(values)?, flag)?;
            }
            "--nco" => {
                let values = take(arguments, &mut cursor, 5, flag)?;
                set_once(
                    &mut nco,
                    (values[0].clone(), NcoContent::new(sourced(&values[1..])?)?),
                    flag,
                )?;
            }
            "--oh" | "--active-h" | "--acid" | "--exclude" => {
                let count = if flag == "--exclude" { 2 } else { 5 };
                let values = take(arguments, &mut cursor, count, flag)?;
                let slot = &values[0];
                if !accounted.insert((flag.as_str(), slot.as_str())) {
                    return Err(invalid(format!(
                        "duplicate {flag} declaration for slot {slot:?}"
                    )));
                }
                match flag.as_str() {
                    "--oh" => {
                        hydroxyl.insert(slot.clone(), OhNumber::new(sourced(&values[1..])?)?);
                    }
                    "--active-h" => {
                        active_h
                            .insert(slot.clone(), EquivalentWeight::new(sourced(&values[1..])?)?);
                    }
                    "--acid" => {
                        acids.insert(slot.clone(), AcidNumber::new(sourced(&values[1..])?)?);
                    }
                    _ => {
                        inactive.insert(slot.clone(), values[1].clone());
                    }
                }
            }
            _ => return Err(invalid(format!("unknown PU option {flag:?}"))),
        }
    };
    let (isocyanate_slot, nco_content) = nco.ok_or_else(|| missing("--nco"))?;
    let binding = PuBinding {
        expected_formulation: expected.ok_or_else(|| missing("--expect-formulation"))?,
        isocyanate_slot,
        nco_content,
        target_index: index.ok_or_else(|| missing("--index"))?,
        hydroxyl,
        active_h,
        acids,
        inactive,
        acid_convention: acid_convention.ok_or_else(|| missing("--acid-convention"))?,
        residual_water_g: residual,
    };
    Ok((
        batch.ok_or_else(|| missing("--batch-g"))?,
        binding,
        design_arguments,
    ))
}

pub(crate) fn set_once<T>(target: &mut Option<T>, value: T, flag: &str) -> Result<()> {
    if target.replace(value).is_some() {
        return Err(invalid(format!("{flag} may occur only once")));
    }
    Ok(())
}

pub(crate) fn sourced(values: &[String]) -> Result<QuantityInput> {
    let bounds = RationalInterval::new(values[0].parse()?, values[1].parse()?)?;
    let source = &values[3];
    match values[2].as_str() {
        "specification" => QuantityInput::specified(bounds, source),
        "measurement" => QuantityInput::measured(bounds, source),
        "illustrative" => QuantityInput::illustrative(bounds, source),
        _ => Err(invalid(
            "source kind must be specification, measurement or illustrative",
        )),
    }
}

pub(crate) fn balance_json(result: &BoundPuBalance, design: String) -> String {
    let binding = result.binding();
    let convention = match binding.acid_convention {
        AcidConvention::CountActiveHydrogen => "count",
        AcidConvention::ExcludeDeclared => "exclude",
    };
    let exclusions = binding
        .inactive
        .iter()
        .map(|(slot, reason)| format!("{}:{}", string(slot), string(reason)))
        .collect::<Vec<_>>()
        .join(",");
    let receipts = result
        .balance()
        .receipts
        .iter()
        .map(pu::receipt_json)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        concat!(
            "{{\"schema\":\"fchem.bound-pu.v1\",\"ok\":true,\"scope\":\"conditional arithmetic\",",
            "\"authority\":\"unadmitted\",\"design\":{},\"expected_formulation\":{},",
            "\"batch_mass_g\":{},\"slot_masses_g\":{},\"isocyanate_slot\":{},",
            "\"target_index\":{},\"acid_convention\":{},\"exclusions\":{{{}}},",
            "\"commanded_water_mass_g\":{},\"water_receipt\":{},",
            "\"supplied_isocyanate_mass_g\":{},\"required_isocyanate_mass\":{},",
            "\"supplied_index\":{},\"supplied_index_receipt\":{},\"kernel_receipts\":[{}]}}"
        ),
        design,
        string(&binding.expected_formulation.display()),
        string(&result.batch_mass_g().to_string()),
        design::rational_map(result.slot_masses_g()),
        string(&binding.isocyanate_slot),
        string(&binding.target_index.value().to_string()),
        string(convention),
        exclusions,
        string(&result.commanded_water_mass_g().to_string()),
        pu::receipt_json(result.water_receipt()),
        string(&result.supplied_isocyanate_mass_g().to_string()),
        pu::quantity(result.balance().required_isocyanate_mass_g, "g"),
        pu::quantity(result.supplied_index(), "index"),
        pu::receipt_json(result.supplied_index_receipt()),
        receipts,
    )
}

pub(crate) fn help_json() -> String {
    let flags = [
        "--recipe FILE (alternative input mode; must be the first binding option; - reads one bounded UTF-8 recipe document from stdin)",
        "Recipe mode accepts only --batch-g, --residual-water-g, --exclude and optional --expect-formulation; property ranges, index and acid convention come from the recipe file. Gram recipes use their resolved declared total; ratio recipes require --batch-g. Other positive slots require explicit exclusions.",
        "--expect-formulation FULL_FORMULATION_ID (recipe.id from the design for which the properties were declared)",
        "--batch-g TOTAL_COMMANDED_GRAMS",
        "--index TARGET_INDEX",
        "--acid-convention count|exclude",
        "--nco ISOCYANATE_SLOT LOW HIGH KIND SOURCE (mass percent)",
        "--oh SLOT LOW HIGH KIND SOURCE (mg KOH/g; may coexist with disjoint --acid sites on the same physical slot)",
        "--active-h SLOT LOW HIGH KIND SOURCE (g/eq)",
        "--acid SLOT LOW HIGH KIND SOURCE (mg KOH/g)",
        "--exclude SLOT RATIONALE",
        "--residual-water-g LOW HIGH KIND SOURCE (participating moisture inside nonwater ingredients, excluding all commanded water slots; declare zero explicitly for dry assumptions)",
        "--design DESIGN_ARGUMENTS (all design arguments follow this flag)",
    ];
    format!(
        "{{\"schema\":\"fchem.bound-pu.help.v1\",\"binding_flags\":{},\"source_kinds\":[\"specification\",\"measurement\",\"illustrative\"],\"design\":{}}}",
        strings(flags.into_iter()),
        design::help_json()
    )
}
