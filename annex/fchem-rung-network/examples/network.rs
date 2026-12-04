#![forbid(unsafe_code)]

//! Recipe-bound ideal network statistics with explicit conversion and functionality.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
pub(crate) mod bound_pu;
#[path = "network/mechanics.rs"]
mod mechanics;
#[path = "network/scission.rs"]
mod scission;

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, take};
use bound_pu::pu::{origin, quantity};
use bound_pu::{set_once, sourced};
use fchem_elements::{Rational, Result};
use fchem_formulation::QuantityInput;
use fchem_formulation::pu::bound::compile_bound_pu;
use fchem_rung_network::bound::{
    BoundNetwork, FunctionalityBin, FunctionalityProfile, NetworkBinding, WaterNetworkModel,
    compile_bound_network,
};
use fchem_rung_network::input::FunctionalityDistribution;
use fchem_rung_network::recursion::{
    GroupSide, NetworkPoint, NetworkRegime, NetworkSolution, SpeciesSol, solve, solve_at,
};
use fchem_rung_network::{GelPoint, gel_point};
use fs_ivl::Interval;

fn main() -> ExitCode {
    let result = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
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

struct Options<'a> {
    binding: NetworkBinding,
    point: Option<Rational>,
    mechanics: mechanics::MechanicsOptions,
    scission: scission::ScissionOptions,
    pu_args: &'a [String],
}

fn insert<T>(map: &mut BTreeMap<String, T>, name: &str, value: T) -> Result<()> {
    if map.insert(name.to_owned(), value).is_some() {
        return Err(invalid(format!("duplicate input for slot {name:?}")));
    }
    Ok(())
}

impl<'a> Options<'a> {
    fn parse(arguments: &'a [String]) -> Result<Self> {
        let mut cursor = 0;
        let mut conversion = None;
        let mut water_model = None;
        let mut point = None;
        let mut functionality = BTreeMap::new();
        let mut selected_equivalents = BTreeMap::new();
        let mut moisture = BTreeMap::new();
        let mut mechanics = mechanics::MechanicsOptions::default();
        let mut scission = scission::ScissionOptions::default();
        let pu_args = loop {
            let flag = arguments.get(cursor).ok_or_else(|| missing("--bound-pu"))?;
            cursor += 1;
            match flag.as_str() {
                "--bound-pu" => break &arguments[cursor..],
                "--conversion" => {
                    set_once(
                        &mut conversion,
                        sourced(take(arguments, &mut cursor, 4, flag)?)?,
                        flag,
                    )?;
                }
                "--functionality" => {
                    let fields = take(arguments, &mut cursor, 3, flag)?;
                    let count = fields[1]
                        .parse()
                        .map_err(|_| invalid("functionality must be an integer in 0..=64"))?;
                    insert(
                        &mut functionality,
                        &fields[0],
                        FunctionalityProfile::uniform(count, &fields[2])?,
                    )?;
                }
                "--functionality-mixture" => {
                    let fields = take(arguments, &mut cursor, 3, flag)?;
                    let count = fields[1]
                        .parse::<usize>()
                        .map_err(|_| invalid("bin count must be in 1..=65"))?;
                    if !(1..=65).contains(&count) {
                        return Err(invalid("bin count must be in 1..=65"));
                    }
                    let bins = take(arguments, &mut cursor, count * 3, flag)?
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .map(|bin| {
                            Ok(FunctionalityBin {
                                functionality: bin[0].parse().map_err(|_| {
                                    invalid("functionality must be an integer in 0..=64")
                                })?,
                                number_fraction: bin[1].parse()?,
                                mass_fraction: bin[2].parse()?,
                            })
                        })
                        .collect::<Result<Vec<_>>>()?;
                    insert(
                        &mut functionality,
                        &fields[0],
                        FunctionalityProfile::new(bins, &fields[2])?,
                    )?;
                }
                "--select-equivalents" | "--residual-water" => {
                    let fields = take(arguments, &mut cursor, 2, flag)?;
                    let map = if flag == "--select-equivalents" {
                        &mut selected_equivalents
                    } else {
                        &mut moisture
                    };
                    insert(map, &fields[0], fields[1].parse()?)?;
                }
                "--water-network" => {
                    if take(arguments, &mut cursor, 1, flag)?[0] != "bifunctional-linker" {
                        return Err(invalid(
                            "supported water network model is bifunctional-linker",
                        ));
                    }
                    set_once(
                        &mut water_model,
                        WaterNetworkModel::BifunctionalLinker,
                        flag,
                    )?;
                }
                "--point-conversion" => {
                    set_once(
                        &mut point,
                        take(arguments, &mut cursor, 1, flag)?[0].parse()?,
                        flag,
                    )?;
                }
                _ if mechanics.parse(flag, arguments, &mut cursor)? => {}
                _ if scission.parse(flag, arguments, &mut cursor)? => {}
                _ => return Err(invalid(format!("unknown network option {flag:?}"))),
            }
        };
        Ok(Self {
            binding: NetworkBinding {
                functionality,
                selected_equivalents,
                residual_water_by_slot_g: moisture,
                water_model,
                conversion_a: conversion.ok_or_else(|| missing("--conversion"))?,
            },
            point,
            mechanics,
            scission,
            pu_args,
        })
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let options = Options::parse(arguments)?;
    let (mass, pu_binding, design_args) = bound_pu::parse_binding(options.pu_args)?;
    let (recipe, route) = design::parse(design_args)?;
    let pu = compile_bound_pu(&recipe, mass, &pu_binding)?;
    let bound = compile_bound_network(&pu, &options.binding)?;
    let solution = solve(bound.input())?;
    let point = options
        .point
        .map(|p| solve_at(bound.input(), p))
        .transpose()?;
    let (densities, plateau) = options.mechanics.output(&solution, &bound)?;
    let scission = options.scission.output(bound.input())?;
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.network.v1","ok":true,"authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""model":{{"name":"ideal A-B step-growth","conversion":"declared input","assumptions":["equal reactivity within each family","independent branches","no intramolecular cycles","single A or B family per precursor","precursor masses conserved for sol inventory","homogeneous whole-network mechanics"]}},"#,
            r#""bound_pu":{},"binding":{},"gel_point":{},"network":{},"densities":{},"plateau":{},"point":{},"scission":{}}}"#
        ),
        bound_pu::balance_json(&pu, design::design_json(design_args, &recipe, &route)?),
        binding_json(&bound),
        gel_json(gel_point(bound.input())?),
        solution_json(&solution),
        densities,
        plateau,
        point.as_ref().map_or_else(|| "null".into(), point_json),
        scission,
    ))
}

fn exact_map(map: &BTreeMap<String, Rational>) -> String {
    let entries = map
        .iter()
        .map(|(key, value)| format!("{}:{}", string(key), string(&value.to_string())))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

fn sourced_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

fn binding_json(bound: &BoundNetwork) -> String {
    let profiles = bound
        .binding()
        .functionality
        .iter()
        .map(|(slot, profile)| {
            let bins = profile
                .bins()
                .iter()
                .map(|bin| {
                    format!(
                        r#"{{"functionality":{},"number_fraction":"{}","mass_fraction":"{}"}}"#,
                        bin.functionality, bin.number_fraction, bin.mass_fraction,
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{}:{{"source":{},"bins":[{}]}}"#,
                string(slot),
                string(profile.source()),
                bins
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let populations = bound.input().a().iter().map(|item| ("A", item))
        .chain(bound.input().b().iter().map(|item| ("B", item)))
        .map(|(side, item)| format!(
            r#"{{"name":{},"slot":{},"side":"{}","functionality":{},"amount_mol":"{}","mass_g":"{}"}}"#,
            string(item.name()),
            bound.species_slots().get(item.name()).map_or_else(|| "null".into(), |s| string(s)),
            side, item.functionality(), item.amount_mol(), item.mass_g(),
        )).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            r#"{{"mass_basis":"participating precursor inventory","a_family":"active hydrogen","b_family":"NCO","#,
            r#""precursor_mass_g":"{}","excluded_feed_mass_g":{},"participating_water_mass_g":"{}","water_model":{},"#,
            r#""attributed_residual_water_g":{},"selected_equivalents":{},"functionality_profiles":{{{}}},"populations":[{}],"conversion_a":{}}}"#
        ),
        bound.input().total_mass_g(),
        exact_map(bound.excluded_mass_g()),
        bound.water_mass_g(),
        bound
            .binding()
            .water_model
            .map_or_else(|| "null".into(), |_| string("bifunctional-linker")),
        exact_map(&bound.binding().residual_water_by_slot_g),
        exact_map(bound.selected_equivalents()),
        profiles,
        populations,
        sourced_json(bound.input().conversion_a(), "1"),
    )
}

fn ivl(value: Interval, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        value.lo(),
        value.hi(),
        string(unit)
    )
}

fn maybe(value: Option<Interval>, unit: &str) -> String {
    value.map_or_else(|| "null".into(), |value| ivl(value, unit))
}

fn distribution(value: &FunctionalityDistribution) -> String {
    let groups = value
        .groups()
        .iter()
        .map(|(f, fraction)| {
            format!(
                r#"{{"functionality":{},"group_fraction":"{}"}}"#,
                f, fraction,
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"{{"group_mol":"{}","number_average":"{}","group_average":"{}","group_fractions":[{}]}}"#,
        value.group_mol(),
        value.number_average(),
        value.group_average(),
        groups,
    )
}

fn gel_json(gel: GelPoint) -> String {
    format!(
        r#"{{"squared_conversion":{},"conversion":{},"exact_conversion":{},"maximum_feasible_conversion_a":"{}","threshold_reachable":{}}}"#,
        gel.radicand
            .map_or_else(|| "null".into(), |x| string(&x.to_string())),
        maybe(gel.root, "1"),
        gel.exact_root
            .map_or_else(|| "null".into(), |x| string(&x.to_string())),
        gel.maximum_conversion_a,
        gel.reachable,
    )
}

fn species_json(species: &BTreeMap<String, SpeciesSol>) -> String {
    let rows = species
        .iter()
        .map(|(name, value)| {
            format!(
                r#"{{"name":{},"side":"{}","initial_mass_fraction":"{}","sol_share":{}}}"#,
                string(name),
                match value.side() {
                    GroupSide::A => "A",
                    GroupSide::B => "B",
                },
                value.initial_mass_fraction(),
                ivl(value.sol_fraction(), "1"),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{rows}]")
}

fn solution_json(solution: &NetworkSolution) -> String {
    let regime = match solution.regime() {
        NetworkRegime::NoGel => "no-gel",
        NetworkRegime::GelThroughout => "gel-throughout",
        NetworkRegime::CrossesGel => "crosses-gel",
    };
    format!(
        concat!(
            r#"{{"regime":"{}","r":"{}","family_a":{},"family_b":{},"conversion_b":{},"#,
            r#""finite_path_a":{},"finite_path_b":{},"sol_fraction":{},"species_sol":{},"dangling_fraction":{},"dangling_enclosure_status":"Conservative","#,
            r#""effective_junction_mol":{},"effective_strand_mol":{},"phantom_effective_strand_mol":{},"endpoint_solutions":[{},{}]}}"#
        ),
        regime,
        solution.input().ratio_a_to_b(),
        distribution(solution.input().side_a()),
        distribution(solution.input().side_b()),
        quantity(solution.input().conversion_b(), "1"),
        ivl(solution.finite_a(), "1"),
        ivl(solution.finite_b(), "1"),
        ivl(solution.sol_fraction(), "1"),
        species_json(solution.species_sol()),
        maybe(solution.dangling_fraction(), "1"),
        ivl(solution.junction_mol(), "mol"),
        ivl(solution.strand_mol(), "mol"),
        ivl(solution.phantom_strand_mol(), "mol"),
        point_json(solution.low_conversion()),
        point_json(solution.high_conversion()),
    )
}

fn point_json(point: &NetworkPoint) -> String {
    let receipt = point.receipt();
    format!(
        concat!(
            r#"{{"conversion_a":"{}","conversion_b":"{}","gelled":{},"finite_path_a":{},"finite_path_b":{},"#,
            r#""sol_fraction":{},"dangling_fraction":{},"effective_junction_mol":{},"effective_strand_mol":{},"#,
            r#""numerical_receipt":{{"iterations":{},"root_width":{},"residual_upper":{}}}}}"#
        ),
        point.conversion_a(),
        point.conversion_b(),
        point.gelled(),
        ivl(point.finite_a(), "1"),
        ivl(point.finite_b(), "1"),
        ivl(point.sol_fraction(), "1"),
        maybe(point.dangling_fraction(), "1"),
        ivl(point.junction_mol(), "mol"),
        ivl(point.strand_mol(), "mol"),
        receipt.steps,
        receipt.survival_root_width,
        receipt.midpoint_residual_upper,
    )
}

fn help_json() -> String {
    let flags = [
        "--conversion LOW HIGH KIND SOURCE (fraction of active-H groups reacted)",
        "--functionality SLOT F SOURCE (uniform functionality)",
        "--functionality-mixture SLOT COUNT SOURCE [F NUMBER_FRACTION MASS_FRACTION]...",
        "--select-equivalents SLOT EQ (required for a ranged PU capacity)",
        "--residual-water SLOT GRAMS (water already inside that ingredient)",
        "--water-network bifunctional-linker (required for positive participating water)",
        "--point-conversion P (optional point within the declared conversion interval)",
        "--bound-pu PU_BINDING_ARGUMENTS --design DESIGN_ARGUMENTS",
    ];
    format!(
        r#"{{"schema":"fchem.network.help.v1","flags":{},"bound_pu":{}}}"#,
        design::strings(
            flags
                .into_iter()
                .chain(mechanics::HELP.iter().copied())
                .chain(scission::HELP.iter().copied())
        ),
        bound_pu::help_json(),
    )
}
