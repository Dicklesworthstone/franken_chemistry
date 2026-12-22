#![forbid(unsafe_code)]

//! Recipe-bound ideal network statistics with explicit conversion and functionality.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
pub(crate) mod bound_pu;
#[path = "network/deformation.rs"]
mod deformation;
#[path = "network/equilibrium.rs"]
mod equilibrium;
#[path = "network/mechanics.rs"]
mod mechanics;
#[path = "../../support/network.rs"]
mod network_input;
#[path = "network/scission.rs"]
mod scission;

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, take};
use bound_pu::pu::quantity;
use bound_pu::set_once;
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, Result};
use fchem_rung_network::bound::BoundNetwork;
use fchem_rung_network::input::FunctionalityDistribution;
use fchem_rung_network::recursion::{
    GroupSide, NetworkPoint, NetworkRegime, NetworkSolution, SpeciesSol, solve, solve_at,
};
use fchem_rung_network::{GelPoint, gel_point};
use network_input::{NetworkArgs, binding_json, sourced_json};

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

pub(crate) struct Options<'a> {
    binding: network_input::NetworkRequest,
    assay_range: bool,
    point: Option<Rational>,
    mechanics: mechanics::MechanicsOptions,
    scission: scission::ScissionOptions,
    pu_args: &'a [String],
}

impl<'a> Options<'a> {
    pub(crate) fn parse(arguments: &'a [String]) -> Result<Self> {
        let mut cursor = 0;
        let mut network = NetworkArgs::default();
        let mut assay_range = None;
        let mut point = None;
        let mut mechanics = mechanics::MechanicsOptions::default();
        let mut scission = scission::ScissionOptions::default();
        let pu_args = loop {
            let flag = arguments.get(cursor).ok_or_else(|| missing("--bound-pu"))?;
            cursor += 1;
            if network.consume(flag, arguments, &mut cursor)? {
                continue;
            }
            match flag.as_str() {
                "--bound-pu" => break &arguments[cursor..],
                "--gel-assay-range" => set_once(&mut assay_range, (), flag)?,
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
            binding: network.finish()?,
            assay_range: assay_range.is_some(),
            point,
            mechanics,
            scission,
            pu_args,
        })
    }

    pub(crate) fn bind(&self) -> Result<(bound_pu::CompiledInput, BoundNetwork)> {
        let input = bound_pu::compile_input(self.pu_args)?;
        let bound = self.binding.compile(&input.bound)?;
        Ok((input, bound))
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    let options = Options::parse(arguments)?;
    let (input, bound) = options.bind()?;
    let range = if options.assay_range {
        match bound.assay_gel_range() {
            Ok(range) => format!(
                r#""gel_assay_range":{{"status":"estimated","support":"outer slot-equivalent box at fixed water and functionality","lower":{},"upper":{}}},"#,
                gel_json(range.lower),
                gel_json(range.upper),
            ),
            Err(error) => format!(
                r#""gel_assay_range":{{"status":"refused","refusal":{}}},"#,
                design::refused(error).output
            ),
        }
    } else {
        String::new()
    };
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
            r#""bound_pu":{},"binding":{},"gel_point":{},{}"network":{},"densities":{},"plateau":{},"point":{},"scission":{}}}"#
        ),
        bound_pu::balance_json(&input.bound, input.design_record),
        binding_json(&bound),
        gel_json(gel_point(bound.input())?),
        range,
        solution_json(&solution),
        densities,
        plateau,
        point.as_ref().map_or_else(|| "null".into(), point_json),
        scission,
    ))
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
        "--point-conversion P (optional point within the declared conversion interval)",
        "--gel-assay-range (bound the ideal gel threshold across PU assays at fixed water and functionality)",
        "--bound-pu PU_BINDING_ARGUMENTS --design DESIGN_ARGUMENTS",
    ];
    format!(
        r#"{{"schema":"fchem.network.help.v1","flags":{},"bound_pu":{}}}"#,
        design::strings(
            network_input::HELP
                .iter()
                .copied()
                .chain(flags)
                .chain(mechanics::HELP.iter().copied())
                .chain(scission::HELP.iter().copied())
        ),
        bound_pu::help_json(),
    )
}
