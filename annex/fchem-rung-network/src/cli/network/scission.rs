//! Optional declared bond-loss sensitivity beside the original recipe network.

use fchem_elements::Result;
use fchem_formulation::QuantityInput;
use fchem_rung_network::{
    NetworkInput, NetworkRegime, RandomBondScission, ReverseGelPoint, ScissionSolution,
    solve_scission,
};

use super::{bound_pu, design, ivl, maybe, sourced_json, species_json};

pub const HELP: &[&str] = &[
    "--scission LOW HIGH KIND SOURCE (fraction of initially formed A-B bonds cleaved)",
    "--scission-model uniform-independent-ab (required with --scission; no time/rate prediction)",
];

#[derive(Default)]
pub struct ScissionOptions {
    fraction: Option<QuantityInput>,
    uniform_ab: Option<()>,
}

impl ScissionOptions {
    pub fn parse(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        match flag {
            "--scission" => bound_pu::set_once(
                &mut self.fraction,
                bound_pu::sourced(design::take(arguments, cursor, 4, flag)?)?,
                flag,
            )?,
            "--scission-model" => {
                let model = &design::take(arguments, cursor, 1, flag)?[0];
                if model != "uniform-independent-ab" {
                    return Err(design::invalid(
                        "only uniform-independent-ab scission is supported; selective cleavage requires a bond-resolved provider",
                    ));
                }
                bound_pu::set_once(&mut self.uniform_ab, (), flag)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn output(&self, initial: &NetworkInput) -> Result<String> {
        match (&self.fraction, self.uniform_ab) {
            (None, None) => {
                Ok(r#"{"status":"absent","reason":"no declared bond-scission support"}"#.into())
            }
            (None, Some(())) => Err(design::missing("--scission")),
            (Some(_), None) => Err(design::missing("--scission-model")),
            (Some(fraction), Some(())) => {
                let scission = RandomBondScission::uniform_independent_ab(fraction.clone())?;
                Ok(scission_json(&solve_scission(initial, &scission)?))
            }
        }
    }
}

fn reverse_json(threshold: ReverseGelPoint) -> String {
    match threshold {
        ReverseGelPoint::NoInitialNetwork => {
            r#"{"status":"absent","reason":"no infinite network at any supported initial conversion"}"#.into()
        }
        ReverseGelPoint::Threshold { fraction, exact_fraction, includes_initial_no_network } => format!(
            r#"{{"status":"estimated","scission_fraction":{},"exact_fraction":{},"includes_initial_no_network":{},"meaning":"fraction of initially formed A-B bonds lost at disappearance of the ideal infinite network"}}"#,
            ivl(fraction, "1"),
            exact_fraction.map_or_else(|| "null".into(), |value| design::string(&value.to_string())),
            includes_initial_no_network,
        ),
    }
}

fn scission_json(result: &ScissionSolution) -> String {
    let network = result.surviving_network();
    let regime = match network.regime() {
        NetworkRegime::NoGel => "no-gel",
        NetworkRegime::CrossesGel => "crosses-gel",
        NetworkRegime::GelThroughout => "gel-throughout",
    };
    format!(
        concat!(
            r#"{{"status":"estimated","model_status":"Estimated","authority":"unadmitted","grants":[],"model":"uniform-independent-ab","#,
            r#""bond_population":"all initially formed A-B bonds","assumptions":["same independent survival probability for every formed A-B bond","precursor molecules remain intact","no new bonds or mass loss","no fragment-size or diffusion prediction"],"#,
            r#""initial_conversion_a":{},"fraction_cleaved":{},"occupied_bond_probability_a":{},"occupied_bond_probability_b":{},"#,
            r#""uncertainty":"full Cartesian support; no statistical independence of input uncertainties asserted","reverse_gel":{},"#,
            r#""surviving_network":{{"regime":"{}","mass_basis":"participating precursor inventory","precursor_mass_g":"{}","#,
            r#""finite_path_a":{},"finite_path_b":{},"sol_fraction":{},"species_sol":{},"dangling_fraction":{},"dangling_enclosure_status":"Conservative","#,
            r#""effective_junction_mol":{},"effective_strand_mol":{},"phantom_effective_strand_mol":{}}},"#,
            r#""service_time":null,"mechanics":{{"status":"absent","reason":"post-scission mechanics needs its own reference state and measured plateau premise"}}}}"#
        ),
        sourced_json(result.initial().conversion_a(), "1"),
        sourced_json(result.scission().fraction(), "1"),
        bound_pu::pu::quantity(result.occupied_bond_probability_a(), "1"),
        bound_pu::pu::quantity(result.occupied_bond_probability_b(), "1"),
        reverse_json(result.reverse_gel()),
        regime,
        network.total_mass_g(),
        ivl(network.finite_a(), "1"),
        ivl(network.finite_b(), "1"),
        ivl(network.sol_fraction(), "1"),
        species_json(network.species_sol()),
        maybe(network.dangling_fraction(), "1"),
        ivl(network.junction_mol(), "mol"),
        ivl(network.strand_mol(), "mol"),
        ivl(network.phantom_strand_mol(), "mol"),
    )
}
