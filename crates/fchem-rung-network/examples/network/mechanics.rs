//! Optional reference-volume mechanics with independently reportable refusals.

use super::bound_pu::design::{missing, refused, string, take};
use super::bound_pu::pu::quantity;
use super::bound_pu::{set_once, sourced};
use super::{ivl, sourced_json};
use fchem_elements::{Rational, RationalInterval, Refusal, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_network::plateau::{
    GAS_CONSTANT_J_PER_MOL_K, MeasuredTg, NetworkDensity, PlateauQuery, PlateauResponse,
    StrandMolarMass,
};
use fchem_rung_network::recursion::NetworkSolution;

pub(super) const HELP: &[&str] = &[
    "--dry-volume-m3 LOW HIGH KIND SOURCE (declared reference volume of the modeled dry population)",
    "--dry-mass-g LOW HIGH KIND SOURCE (optional retained dry mass of that population; required for mass density and M_c)",
    "--plateau-scope FAMILY_OR_PHASE (caller-declared scope of the homogeneous ideal network)",
    "--temperature-k LOW HIGH KIND SOURCE (absolute use-temperature interval)",
    "--frequency-hz LOW HIGH (positive frequency band for the reported plateau members)",
    "--tg-k LOW HIGH SOURCE METHOD FAMILY_OR_PHASE (method-keyed measured Tg band in kelvin)",
    "--plateau-margin-k MARGIN (positive margin; use-temperature lower endpoint must exceed Tg upper endpoint plus margin)",
];

#[derive(Default)]
pub(super) struct MechanicsOptions {
    volume: Option<QuantityInput>,
    mass: Option<QuantityInput>,
    scope: Option<String>,
    temperature: Option<QuantityInput>,
    frequency: Option<RationalInterval>,
    tg: Option<Result<MeasuredTg>>,
    margin: Option<Rational>,
}

impl MechanicsOptions {
    pub(super) fn parse(
        &mut self,
        flag: &str,
        arguments: &[String],
        cursor: &mut usize,
    ) -> Result<bool> {
        match flag {
            "--dry-volume-m3" => {
                let fields = take(arguments, cursor, 4, flag)?;
                set_once(&mut self.volume, sourced(fields)?, flag)?;
            }
            "--dry-mass-g" => {
                let fields = take(arguments, cursor, 4, flag)?;
                set_once(&mut self.mass, sourced(fields)?, flag)?;
            }
            "--plateau-scope" => {
                let scope = &take(arguments, cursor, 1, flag)?[0];
                set_once(&mut self.scope, scope.clone(), flag)?;
            }
            "--temperature-k" => {
                let fields = take(arguments, cursor, 4, flag)?;
                set_once(&mut self.temperature, sourced(fields)?, flag)?;
            }
            "--frequency-hz" => {
                let fields = take(arguments, cursor, 2, flag)?;
                let interval = RationalInterval::new(fields[0].parse()?, fields[1].parse()?)?;
                set_once(&mut self.frequency, interval, flag)?;
            }
            "--tg-k" => {
                let fields = take(arguments, cursor, 5, flag)?;
                // Keep a failed Tg premise attached to this optional output.
                // Gelation and sol inventory remain available independently.
                let measurement = || {
                    let bounds = RationalInterval::new(fields[0].parse()?, fields[1].parse()?)?;
                    let input = QuantityInput::measured(bounds, &fields[2])?;
                    MeasuredTg::new(&fields[4], &fields[3], input)
                };
                set_once(&mut self.tg, measurement(), flag)?;
            }
            "--plateau-margin-k" => {
                let margin = &take(arguments, cursor, 1, flag)?[0];
                set_once(&mut self.margin, margin.parse()?, flag)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub(super) fn output(self, solution: &NetworkSolution) -> Result<(String, String)> {
        let plateau_requested = self.scope.is_some()
            || self.temperature.is_some()
            || self.frequency.is_some()
            || self.tg.is_some()
            || self.margin.is_some();
        let density = match (self.volume, self.mass) {
            (Some(volume), Some(mass)) => Some(NetworkDensity::from_solution_with_mass(
                solution, volume, mass,
            )),
            (Some(volume), None) => Some(NetworkDensity::from_solution(solution, volume)),
            (None, Some(_)) => Some(Err(missing("--dry-volume-m3"))),
            (None, None) => None,
        };
        let density_json = match density.as_ref() {
            Some(Ok(value)) => density_json(value),
            Some(Err(error)) => refused_json(error.clone()),
            None => absent(
                "Supply --dry-volume-m3 to derive molar densities; --dry-mass-g additionally enables mass density and M_c.",
            ),
        };
        if !plateau_requested {
            return Ok((
                density_json,
                absent(
                    "Supply the plateau scope, use temperature, frequency, measured Tg and temperature margin.",
                ),
            ));
        }
        let response = || {
            let density = density.ok_or_else(|| missing("--dry-volume-m3"))??;
            let scope = self.scope.ok_or_else(|| missing("--plateau-scope"))?;
            let temperature = self.temperature.ok_or_else(|| missing("--temperature-k"))?;
            let frequency = self.frequency.ok_or_else(|| missing("--frequency-hz"))?;
            let query = PlateauQuery::new(
                scope,
                temperature,
                frequency,
                self.tg.transpose()?,
                self.margin,
            )?;
            PlateauResponse::from_density(density, query)
        };
        let plateau_json = match response() {
            Ok(value) => plateau_json(&value),
            Err(error) => refused_json(error),
        };
        Ok((density_json, plateau_json))
    }
}

fn absent(reason: &str) -> String {
    format!(r#"{{"status":"absent","reason":{}}}"#, string(reason))
}

fn refused_json(error: Refusal) -> String {
    format!(
        r#"{{"status":"refused","refusal":{}}}"#,
        refused(error).output
    )
}

fn density_json(value: &NetworkDensity) -> String {
    let molar_mass = match value.strand_molar_mass() {
        StrandMolarMass::Finite(bounds) => format!(
            r#"{{"status":"estimated","quantity":{}}}"#,
            ivl(bounds, "kg/mol")
        ),
        StrandMolarMass::NoNetwork => {
            absent("No network forms on the declared conversion support.")
        }
        StrandMolarMass::MissingReferenceMass => absent(
            "Supply --dry-mass-g for this participating population; precursor mass does not establish retained dry mass.",
        ),
        StrandMolarMass::IncludesNoNetwork {
            lower_bound_kg_per_mol,
        } => format!(
            r#"{{"status":"unbounded-above","lo":{lower_bound_kg_per_mol},"hi":null,"unit":"kg/mol","reason":"The strand-amount enclosure includes zero."}}"#
        ),
    };
    let reference_mass = value.reference_mass_g().map_or_else(
        || absent("No retained dry mass was supplied for this participating population."),
        |mass| sourced_json(mass, "g"),
    );
    let mass_density = value.mass_density_kg_m3().map_or_else(
        || absent("Supply --dry-mass-g; no reaction mass loss or precursor mass retention is inferred."),
        |bounds| ivl(bounds, "kg/m^3"),
    );
    format!(
        concat!(
            r#"{{"status":"estimated","authority":"unadmitted","volume_basis":"declared-reference","#,
            r#""mass_basis":"independently-supplied-retained-dry-mass","reference_volume":{},"reference_mass":{},"#,
            r#""conversion_a":{},"crosslink_density_effective":{},"#,
            r#""junction_density":{},"phantom_effective_density":{},"mass_density":{},"strand_molar_mass":{}}}"#
        ),
        sourced_json(value.reference_volume_m3(), "m^3"),
        reference_mass,
        quantity(value.input().conversion_a().bounds(), "1"),
        ivl(value.strand_mol_m3(), "mol/m^3"),
        ivl(value.junction_mol_m3(), "mol/m^3"),
        ivl(value.phantom_strand_mol_m3(), "mol/m^3"),
        mass_density,
        molar_mass,
    )
}

fn plateau_json(value: &PlateauResponse) -> String {
    let query = value.query();
    let tg = query.tg();
    format!(
        concat!(
            r#"{{"status":"estimated","authority":"unadmitted","modulus":"shear","volume_basis":"declared-reference","#,
            r#""family_or_phase":{},"reference_volume":{},"use_temperature":{},"frequency_band":{},"#,
            r#""measured_tg":{{"temperature":{},"method":{},"family_or_phase":{}}},"#,
            r#""margin_k":{},"gas_constant_j_per_mol_k":"{}","#,
            r#""affine_permanent_shear":{},"phantom_permanent_shear":{},"#,
            r#""temporary_entanglement":{},"trapped_entanglement":{},"#,
            r#""interpretation":"Conditional homogeneous ideal-model members on a caller-declared family/phase; their spread is not a physical error bound."}}"#
        ),
        string(query.scope()),
        sourced_json(value.density().reference_volume_m3(), "m^3"),
        sourced_json(query.use_temperature_k(), "K"),
        quantity(query.frequency_hz(), "Hz"),
        sourced_json(tg.temperature_k(), "K"),
        string(tg.method()),
        string(tg.scope()),
        string(&query.margin_k().to_string()),
        GAS_CONSTANT_J_PER_MOL_K,
        ivl(value.affine_permanent_shear_pa(), "Pa"),
        ivl(value.phantom_permanent_shear_pa(), "Pa"),
        absent("A relaxing-entanglement model and its parameters are required."),
        absent("A trapping model, its factor and precursor entanglement data are required."),
    )
}
