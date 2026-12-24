//! Optional reference-volume mechanics with independently reportable refusals.

use std::collections::BTreeMap;

use super::bound_pu::design::{invalid, missing, refused, string, take};
use super::bound_pu::pu::quantity;
use super::bound_pu::{set_once, sourced};
use super::deformation::{DeformationQuery, parse_face_load};
use super::equilibrium::YoungQuery;
use super::{ivl, sourced_json};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_network::bound::BoundNetwork;
use fchem_rung_network::deformation::FaceNormalLoad;
use fchem_rung_network::entanglement::{
    EntangledPlateauResponse, EntanglementModel, EntanglementReference, LangleyLinearPrecursors,
};
use fchem_rung_network::plateau::{
    GAS_CONSTANT_J_PER_MOL_K, MeasuredTg, NetworkDensity, PlateauQuery, PlateauResponse,
    StrandMolarMass,
};
use fchem_rung_network::recursion::NetworkSolution;

pub(super) const HELP: &[&str] = &[
    "--dry-volume-m3 LOW HIGH KIND SOURCE (declared reference volume of the modeled dry population: the whole batch, not a cut piece)",
    "--dry-mass-g LOW HIGH KIND SOURCE (optional retained dry mass of that population; required for mass density and M_c)",
    "--plateau-scope FAMILY_OR_PHASE (caller-declared scope of the homogeneous ideal network)",
    "--temperature-k LOW HIGH KIND SOURCE (absolute use-temperature interval)",
    "--frequency-hz LOW HIGH (positive frequency band for the reported plateau members)",
    "--tg-k LOW HIGH SOURCE METHOD FAMILY_OR_PHASE (method-keyed measured Tg band in kelvin)",
    "--plateau-margin-k MARGIN (positive margin; use-temperature lower endpoint must exceed Tg upper endpoint plus margin)",
    "--face-normal-stress NX NY NZ LOW_PA HIGH_PA KIND SOURCE FRAME CHECKPOINT (with --deformed-shear; signed force per current face area, tension positive)",
    "--deformed-shear MEMBER FAMILY_OR_PHASE FRAME CHECKPOINT SOURCE F11 F12 F13 F21 F22 F23 F31 F32 F33 (affine or phantom; dry-to-current gradient in the stated frame)",
    "--equilibrium-young MEMBER isotropic-dry K_LOW_PA K_HIGH_PA KIND SOURCE FAMILY_OR_PHASE TEMP_LOW_K TEMP_HIGH_K CONVERSION_LOW CONVERSION_HIGH (member: affine, phantom or trapped)",
    "--entanglement-plateau-pa LOW HIGH KIND SOURCE (precursor shear plateau already on the same dry network reference volume)",
    "--entanglement-h LOW HIGH KIND SOURCE (junction constraint factor in [0,1]: affine 0, phantom 1)",
    "--entanglement-reference FAMILY_OR_PHASE METHOD TEMP_LOW_K TEMP_HIGH_K FREQ_LOW_HZ FREQ_HIGH_HZ (source validity bands)",
    "--entanglement-linear-slot SLOT CONTOUR_FRACTION (repeat for positive bifunctional populations; exact fractions sum to one)",
    "--entanglement-topology-source SOURCE (declares linear two-ended contours and independent random entanglement partners)",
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
    entanglement: EntanglementOptions,
    equilibrium: Option<Result<YoungQuery>>,
    deformation: Option<Result<DeformationQuery>>,
    face_load: Option<Result<FaceNormalLoad>>,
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
            "--face-normal-stress" => {
                let fields = take(arguments, cursor, 9, flag)?;
                set_once(&mut self.face_load, parse_face_load(fields), flag)?;
            }
            "--deformed-shear" => {
                let fields = take(arguments, cursor, 14, flag)?;
                set_once(&mut self.deformation, DeformationQuery::parse(fields), flag)?;
            }
            "--equilibrium-young" => {
                let fields = take(arguments, cursor, 11, flag)?;
                set_once(&mut self.equilibrium, YoungQuery::parse(fields), flag)?;
            }
            _ => return self.entanglement.parse(flag, arguments, cursor),
        }
        Ok(true)
    }

    pub(super) fn output(
        self,
        solution: &NetworkSolution,
        bound: &BoundNetwork,
    ) -> Result<(String, String)> {
        let entanglement = self.entanglement;
        let plateau_requested = self.scope.is_some()
            || self.temperature.is_some()
            || self.frequency.is_some()
            || self.tg.is_some()
            || self.margin.is_some()
            || entanglement.requested()
            || self.equilibrium.is_some()
            || self.deformation.is_some()
            || self.face_load.is_some();
        let density = match (self.volume, self.mass) {
            (Some(volume), Some(mass)) => Some(NetworkDensity::from_solution_with_mass(
                solution, volume, mass,
            )),
            (Some(volume), None) => Some(NetworkDensity::from_solution(solution, volume)),
            (None, Some(_)) => Some(Err(missing("--dry-volume-m3"))),
            (None, None) => None,
        }
        .map(|density| density.and_then(NetworkDensity::of_the_whole_batch));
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
            Ok(value) => {
                let evaluated = entanglement
                    .requested()
                    .then(|| entanglement.evaluate(solution, &value, bound));
                let young = self.equilibrium.map(|query| {
                    query
                        .and_then(|q| q.output(&value, evaluated.as_ref()))
                        .unwrap_or_else(refused_json)
                });
                let (trapped, temporary) = entanglement.output(evaluated.as_ref());
                let deformed = match (self.deformation, self.face_load) {
                    (Some(query), load) => Some(
                        query
                            .and_then(|q| q.output(&value, load))
                            .unwrap_or_else(refused_json),
                    ),
                    (None, Some(_)) => Some(refused_json(missing("--deformed-shear"))),
                    (None, None) => None,
                };
                plateau_json(&value, trapped, temporary, young, deformed)
            }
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

fn plateau_json(
    value: &PlateauResponse,
    trapped: String,
    temporary: String,
    young: Option<String>,
    deformed: Option<String>,
) -> String {
    let deformed = deformed.map_or_else(String::new, |record| {
        format!(r#""deformed_shear":{record},"#)
    });
    let young = young.map_or_else(String::new, |record| {
        format!(r#""equilibrium_young":{record},"#)
    });
    let query = value.query();
    let tg = query.tg();
    format!(
        concat!(
            r#"{{"status":"estimated","authority":"unadmitted","modulus":"shear","volume_basis":"declared-reference","#,
            r#""family_or_phase":{},"reference_volume":{},"use_temperature":{},"frequency_band":{},"#,
            r#""measured_tg":{{"temperature":{},"method":{},"family_or_phase":{}}},"#,
            r#""margin_k":{},"gas_constant_j_per_mol_k":"{}","#,
            r#""affine_permanent_shear":{},"phantom_permanent_shear":{},"#,
            r#""temporary_entanglement":{},"trapped_entanglement":{},{}{}"#,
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
        temporary,
        trapped,
        young,
        deformed,
    )
}

#[derive(Default)]
struct EntanglementOptions {
    plateau: Option<QuantityInput>,
    h: Option<QuantityInput>,
    reference: Option<Result<EntanglementReference>>,
    linear_slots: BTreeMap<String, Rational>,
    topology_source: Option<String>,
}

impl EntanglementOptions {
    fn requested(&self) -> bool {
        self.plateau.is_some()
            || self.h.is_some()
            || self.reference.is_some()
            || !self.linear_slots.is_empty()
            || self.topology_source.is_some()
    }

    fn parse(&mut self, flag: &str, arguments: &[String], cursor: &mut usize) -> Result<bool> {
        match flag {
            "--entanglement-plateau-pa" => {
                set_once(
                    &mut self.plateau,
                    sourced(take(arguments, cursor, 4, flag)?)?,
                    flag,
                )?;
            }
            "--entanglement-h" => {
                set_once(
                    &mut self.h,
                    sourced(take(arguments, cursor, 4, flag)?)?,
                    flag,
                )?;
            }
            "--entanglement-reference" => {
                let fields = take(arguments, cursor, 6, flag)?;
                let reference = || {
                    EntanglementReference::new(
                        &fields[0],
                        &fields[1],
                        RationalInterval::new(fields[2].parse()?, fields[3].parse()?)?,
                        RationalInterval::new(fields[4].parse()?, fields[5].parse()?)?,
                    )
                };
                set_once(&mut self.reference, reference(), flag)?;
            }
            "--entanglement-linear-slot" => {
                let fields = take(arguments, cursor, 2, flag)?;
                if self
                    .linear_slots
                    .insert(fields[0].clone(), fields[1].parse()?)
                    .is_some()
                {
                    return Err(invalid(format!(
                        "duplicate entangling slot {:?}",
                        fields[0]
                    )));
                }
            }
            "--entanglement-topology-source" => {
                set_once(
                    &mut self.topology_source,
                    take(arguments, cursor, 1, flag)?[0].clone(),
                    flag,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn evaluate(
        &self,
        solution: &NetworkSolution,
        chemical: &PlateauResponse,
        bound: &BoundNetwork,
    ) -> Result<EntangledPlateauResponse> {
        if self.linear_slots.is_empty() {
            return Err(missing("--entanglement-linear-slot"));
        }
        let mut fractions = BTreeMap::new();
        for (slot, fraction) in &self.linear_slots {
            let population = bound
                .input()
                .a()
                .iter()
                .chain(bound.input().b())
                .find(|species| {
                    species.functionality() == 2
                        && species.amount_mol() > Rational::ZERO
                        && bound.species_slots().get(species.name()) == Some(slot)
                });
            let Some(population) = population else {
                return Err(Refusal::new(
                    RefusalCode::RungSlotSemantics,
                    format!("slot {slot:?} has no participating positive bifunctional population"),
                    "Select a linear two-ended precursor population and declare its contour fraction; functionality alone does not establish a branched contour model.",
                ));
            };
            fractions.insert(population.name().to_owned(), *fraction);
        }
        let topology = LangleyLinearPrecursors::new(
            fractions,
            self.topology_source
                .clone()
                .ok_or_else(|| missing("--entanglement-topology-source"))?,
        )?;
        let model = EntanglementModel::on_declared_dry_reference(
            self.plateau
                .clone()
                .ok_or_else(|| missing("--entanglement-plateau-pa"))?,
            self.h.clone().ok_or_else(|| missing("--entanglement-h"))?,
            self.reference
                .clone()
                .ok_or_else(|| missing("--entanglement-reference"))??,
            topology,
        )?;
        EntangledPlateauResponse::from_response(chemical.clone(), solution, model)
    }

    fn output(&self, evaluated: Option<&Result<EntangledPlateauResponse>>) -> (String, String) {
        let Some(evaluated) = evaluated else {
            return (
                absent(
                    "Supply an explicit linear-precursor trapping model and sourced entanglement parameters.",
                ),
                absent(
                    "Supply the precursor plateau and trapping declaration to separate its relaxing amplitude.",
                ),
            );
        };
        match evaluated {
            Ok(value) => {
                let temporary = format!(
                    r#"{{"status":"estimated","authority":"unadmitted","shear_amplitude":{},"interpretation":"Relaxing amplitude in the declared precursor-plateau band; relaxation spectrum unspecified, no equilibrium contribution."}}"#,
                    ivl(value.temporary_shear_pa(), "Pa"),
                );
                (entanglement_json(value, &self.linear_slots), temporary)
            }
            Err(error) => (refused_json(error.clone()), refused_json(error.clone())),
        }
    }
}

fn entanglement_json(
    value: &EntangledPlateauResponse,
    linear_slots: &BTreeMap<String, Rational>,
) -> String {
    let model = value.model();
    let reference = model.reference();
    let entries = linear_slots
        .iter()
        .map(|(name, share)| format!("{}:{}", string(name), string(&share.to_string())))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        concat!(
            r#"{{"status":"estimated","authority":"unadmitted","model":"Langley independent four-tail linear-precursor trapping","#,
            r#""precursor_plateau":{},"h":{},"topology_source":{},"linear_slot_contour_fractions":{{{}}},"#,
            r#""reference":{{"family_or_phase":{},"method":{},"temperature_band":{},"frequency_band":{},"volume_basis":"same-declared-dry-network-reference"}},"#,
            r#""active_contour_fraction":{},"trapping_factor":{},"chemical_permanent_shear":{},"#,
            r#""trapped_permanent_shear":{},"permanent_shear":{},"finite_frequency_shear":{},"#,
            r#""interpretation":"Conditional third permanent model member, with the temporary amplitude reported separately; no physical error bound or empirical admission."}}"#,
        ),
        sourced_json(model.precursor_plateau_pa(), "Pa"),
        sourced_json(model.h(), "1"),
        string(model.topology().source()),
        entries,
        string(reference.scope()),
        string(reference.method()),
        quantity(reference.temperature_k(), "K"),
        quantity(reference.frequency_hz(), "Hz"),
        ivl(value.active_contour_fraction(), "1"),
        ivl(value.trapping_factor(), "1"),
        ivl(value.chemical_permanent_shear_pa(), "Pa"),
        ivl(value.trapped_permanent_shear_pa(), "Pa"),
        ivl(value.permanent_shear_pa(), "Pa"),
        ivl(value.finite_frequency_shear_pa(), "Pa"),
    )
}
