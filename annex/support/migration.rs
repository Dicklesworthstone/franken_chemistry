//! Shared sourced mobile-inventory input and JSON projections for transport examples.

use super::bound_pu::design::{missing, string, take};
use super::bound_pu::pu::{origin, quantity};
use super::bound_pu::{set_once, sourced};
use fchem_claim::slot::{
    AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame, SlotSemantics,
};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};
use std::collections::BTreeMap;

pub fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply explicit nonreacting bins, their mass supports and sourced diffusion declarations; use --help for the input schema.",
    )
}

#[derive(Clone)]
struct Bin {
    origin: MobileOrigin,
    mass_kg: RationalInterval,
    diffusion: QuantityInput,
}

struct Support {
    temperature_k: RationalInterval,
    concentration_kg_m3: RationalInterval,
    state: String,
    source: String,
}

fn insert<T>(map: &mut BTreeMap<String, T>, id: &str, value: T, option: &str) -> Result<()> {
    if map.insert(id.to_owned(), value).is_some() {
        return Err(invalid(format!("{option} repeats bin {id:?}")));
    }
    Ok(())
}

pub fn bounds(values: &[String]) -> Result<RationalInterval> {
    RationalInterval::new(values[0].parse()?, values[1].parse()?)
}

pub fn face(value: &str) -> Result<Face> {
    match value {
        "top" => Ok(Face::Top),
        "substrate" => Ok(Face::Substrate),
        _ => Err(invalid("face must be top or substrate")),
    }
}

fn mobile_origin(value: &str) -> Result<MobileOrigin> {
    match value {
        "chemical-sol" => Ok(MobileOrigin::ChemicalSol),
        "additive" => Ok(MobileOrigin::Additive),
        "external-top" => Ok(MobileOrigin::External { face: Face::Top }),
        "external-substrate" => Ok(MobileOrigin::External {
            face: Face::Substrate,
        }),
        "external" => MobileOrigin::external(None),
        _ => Err(invalid(
            "bin origin must be chemical-sol, additive, external-top or external-substrate",
        )),
    }
}

pub fn diffusion_spec(values: &[String]) -> Result<DiffusionSpec> {
    let kind = match values[0].as_str() {
        "self-tracer" => DiffusionKind::SelfTracer,
        "maxwell-stefan" => DiffusionKind::MaxwellStefan,
        "onsager" => DiffusionKind::Onsager,
        "fick-mutual" => DiffusionKind::FickMutual,
        _ => return Err(invalid("unknown diffusion kind")),
    };
    let frame = match values[1].as_str() {
        "volume" => FluxFrame::Volume,
        "mass" => FluxFrame::Mass,
        "molar" => FluxFrame::Molar,
        "polymer" => FluxFrame::Polymer,
        _ => return Err(invalid("unknown diffusion flux frame")),
    };
    let basis = match values[2].as_str() {
        "mass-per-current-volume" => ConcentrationBasis::MassPerCurrentVolume,
        "mass-fraction" => ConcentrationBasis::MassFraction,
        "volume-fraction" => ConcentrationBasis::VolumeFraction,
        _ => return Err(invalid("unknown diffusion concentration basis")),
    };
    let axes = ["T", "c", "state"]
        .into_iter()
        .map(|axis| AxisId::new(axis).expect("fixed valid diffusion axis"))
        .collect();
    DiffusionSpec::new(kind, frame, basis, axes).map_err(|error| {
        Refusal::new(
            RefusalCode::DiffusionKind,
            error.reason,
            "Declare diffusion kind, frame, concentration basis and support over T, c and state.",
        )
    })
}

/// The inventory grammar is independent of the consuming transport model.
#[derive(Default)]
pub struct InventoryArgs {
    film_mass: Option<Rational>,
    chemical_sol: Option<RationalInterval>,
    source: Option<String>,
    semantics: Option<DiffusionSpec>,
    bins: BTreeMap<String, Bin>,
    supports: BTreeMap<String, Support>,
    assumptions: BTreeMap<String, (String, String)>,
    external: BTreeMap<String, (Face, QuantityInput)>,
}

/// Initially outside the film; the finite-film caller supplies its boundary charge.
pub struct ExternalDescriptor {
    pub id: String,
    pub intake_face: Face,
    pub diffusion: ConstantDiffusion,
    pub bin_assumption: String,
    pub nonreacting_source: String,
}

impl InventoryArgs {
    /// Additional grammar opt-in for finite-film source-only ingress. The early
    /// model never calls this and keeps rejecting --external-bin.
    pub fn consume_external(
        &mut self,
        flag: &str,
        arguments: &[String],
        cursor: &mut usize,
    ) -> Result<bool> {
        if flag != "--external-bin" {
            return Ok(false);
        }
        let values = take(arguments, cursor, 6, flag)?;
        insert(
            &mut self.external,
            &values[0],
            (face(&values[1])?, sourced(&values[2..6])?),
            flag,
        )?;
        Ok(true)
    }

    fn definition(
        &mut self,
        id: &str,
        value: QuantityInput,
    ) -> Result<(ConstantDiffusion, String, String)> {
        let support = self
            .supports
            .remove(id)
            .ok_or_else(|| missing(&format!("--bin-support for {id:?}")))?;
        let (assumption, nonreacting_source) = self
            .assumptions
            .remove(id)
            .ok_or_else(|| missing(&format!("--bin-assumption for {id:?}")))?;
        let diffusion = ConstantDiffusion::new(
            self.semantics
                .as_ref()
                .ok_or_else(|| missing("--diffusion-semantics"))?
                .clone(),
            value,
            support.temperature_k,
            support.concentration_kg_m3,
            support.state,
            support.source,
        )?;
        Ok((diffusion, assumption, nonreacting_source))
    }
    /// Consume a recognized option; the caller already consumed its flag.
    /// An unrecognized option leaves the cursor and builder untouched.
    pub fn consume(
        &mut self,
        flag: &str,
        arguments: &[String],
        cursor: &mut usize,
    ) -> Result<bool> {
        match flag {
            "--film-mass-kg" => set_once(
                &mut self.film_mass,
                take(arguments, cursor, 1, flag)?[0].parse()?,
                flag,
            )?,
            "--chemical-sol-mass-kg" => set_once(
                &mut self.chemical_sol,
                bounds(take(arguments, cursor, 2, flag)?)?,
                flag,
            )?,
            "--inventory-source" => set_once(
                &mut self.source,
                take(arguments, cursor, 1, flag)?[0].clone(),
                flag,
            )?,
            "--diffusion-semantics" => set_once(
                &mut self.semantics,
                diffusion_spec(take(arguments, cursor, 3, flag)?)?,
                flag,
            )?,
            "--bin" => {
                let values = take(arguments, cursor, 8, flag)?;
                insert(
                    &mut self.bins,
                    &values[0],
                    Bin {
                        origin: mobile_origin(&values[1])?,
                        mass_kg: bounds(&values[2..4])?,
                        diffusion: sourced(&values[4..8])?,
                    },
                    flag,
                )?;
            }
            "--bin-support" => {
                let values = take(arguments, cursor, 7, flag)?;
                insert(
                    &mut self.supports,
                    &values[0],
                    Support {
                        temperature_k: bounds(&values[1..3])?,
                        concentration_kg_m3: bounds(&values[3..5])?,
                        state: values[5].clone(),
                        source: values[6].clone(),
                    },
                    flag,
                )?;
            }
            "--bin-assumption" => {
                let values = take(arguments, cursor, 3, flag)?;
                insert(
                    &mut self.assumptions,
                    &values[0],
                    (values[1].clone(), values[2].clone()),
                    flag,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn finish(self) -> Result<MobileSpeciesInventory> {
        if !self.external.is_empty() {
            return Err(invalid(
                "initially external sources require the finite-film transport consumer",
            ));
        }
        self.finish_with_external().map(|(inventory, _)| inventory)
    }

    /// Additional sources for an already bound inventory. No initial-film
    /// mass, species, support or source declaration may replace its owner.
    pub fn finish_external(mut self) -> Result<Vec<ExternalDescriptor>> {
        if self.film_mass.is_some()
            || self.chemical_sol.is_some()
            || self.source.is_some()
            || !self.bins.is_empty()
        {
            return Err(invalid(
                "the initial film inventory is recipe-bound; film mass, chemical-sol total, bins and inventory source cannot be overridden in the transport section",
            ));
        }
        for id in self.supports.keys().chain(self.assumptions.keys()) {
            if !self.external.contains_key(id) {
                return Err(invalid(format!(
                    "transport-side support or assumption for {id:?} does not belong to a new external-only source; retained recipe-bin declarations cannot be replaced",
                )));
            }
        }
        if self.external.is_empty() && self.semantics.is_some() {
            return Err(invalid(
                "transport-side diffusion semantics require an external-only source; recipe-bin semantics are retained from their original declarations",
            ));
        }
        self.external_descriptors()
    }

    fn external_descriptors(&mut self) -> Result<Vec<ExternalDescriptor>> {
        let mut external = Vec::with_capacity(self.external.len());
        for (id, (intake_face, value)) in std::mem::take(&mut self.external) {
            let (diffusion, bin_assumption, nonreacting_source) = self.definition(&id, value)?;
            external.push(ExternalDescriptor {
                id,
                intake_face,
                diffusion,
                bin_assumption,
                nonreacting_source,
            });
        }
        Ok(external)
    }

    pub fn finish_with_external(
        mut self,
    ) -> Result<(MobileSpeciesInventory, Vec<ExternalDescriptor>)> {
        for id in self.supports.keys().chain(self.assumptions.keys()) {
            if !self.bins.contains_key(id) && !self.external.contains_key(id) {
                return Err(invalid(format!("declaration refers to unknown bin {id:?}")));
            }
        }
        if self.bins.keys().any(|id| self.external.contains_key(id)) {
            return Err(invalid(
                "a bin cannot be both initially in the film and an external-only source",
            ));
        }
        let mut species = Vec::with_capacity(self.bins.len());
        for (id, bin) in std::mem::take(&mut self.bins) {
            let (diffusion, assumption, nonreacting_source) =
                self.definition(&id, bin.diffusion)?;
            species.push(MobileSpecies::new(
                id,
                bin.origin,
                bin.mass_kg,
                diffusion,
                assumption,
                nonreacting_source,
            )?);
        }
        let external = self.external_descriptors()?;
        let inventory = MobileSpeciesInventory::new(
            self.film_mass.ok_or_else(|| missing("--film-mass-kg"))?,
            self.chemical_sol
                .ok_or_else(|| missing("--chemical-sol-mass-kg"))?,
            species,
            self.source.ok_or_else(|| missing("--inventory-source"))?,
        )?;
        Ok((inventory, external))
    }
}

pub fn rational(value: Rational, unit: &str) -> String {
    quantity(RationalInterval::point(value), unit)
}

pub fn interval(value: Interval, unit: &str) -> String {
    format!(
        r#"{{"lo":{},"hi":{},"unit":{}}}"#,
        value.lo(),
        value.hi(),
        string(unit),
    )
}

pub fn source_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

pub fn face_text(face: Face) -> &'static str {
    match face {
        Face::Top => "top",
        Face::Substrate => "substrate",
    }
}

pub fn bin_json(bin: &MobileSpecies) -> String {
    let origin = match bin.origin() {
        MobileOrigin::ChemicalSol => r#"{"kind":"chemical-sol"}"#.to_owned(),
        MobileOrigin::Additive => r#"{"kind":"additive"}"#.to_owned(),
        MobileOrigin::External { face } => format!(
            r#"{{"kind":"external","initial_reservoir":"bulk","declared_intake_face":{}}}"#,
            string(face_text(face)),
        ),
    };
    let diffusion = bin.diffusion();
    format!(
        concat!(
            r#"{{"id":{},"origin":{},"declared_bulk_mass":{},"feasible_bulk_mass":{},"#,
            r#""bin_assumption":{},"nonreacting_source":{},"diffusion":{{"semantics":{},"value":{},"#,
            r#""valid_temperature":{},"valid_concentration":{},"state":{},"support_source":{}}}}}"#
        ),
        string(bin.id()),
        origin,
        quantity(bin.declared_bulk_mass_kg(), "kg"),
        quantity(bin.bulk_mass_kg(), "kg"),
        string(bin.bin_assumption()),
        string(bin.nonreacting_source()),
        string(&SlotSemantics::Diffusion(diffusion.spec().clone()).to_text()),
        source_json(diffusion.d_m2_s(), "m^2/s"),
        quantity(diffusion.valid_temperature_k(), "K"),
        quantity(diffusion.valid_concentration_kg_m3(), "kg/m^3"),
        string(diffusion.state()),
        string(diffusion.source()),
    )
}
