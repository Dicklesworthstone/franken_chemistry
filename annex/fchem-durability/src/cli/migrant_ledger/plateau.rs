//! Authored damaged-state plateau cards and provenance output.

use super::{
    count, float_interval_json, invalid, rational_interval_json, set_once, string, topology_json,
};
use fchem_durability::{DamagedNetworkReference, HistoryPlateauSolution, RetainedNetworkMass};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_network::plateau::{MeasuredTg, PlateauQuery, StrandMolarMass};
use std::collections::BTreeMap;

pub(super) struct Card {
    pub reference: DamagedNetworkReference,
    pub query: PlateauQuery,
}

struct StateDeclaration {
    network: String,
    after_steps: usize,
    scope: String,
    source: String,
    premise: String,
}

#[derive(Default)]
struct Pending {
    state: Option<StateDeclaration>,
    volume: Option<QuantityInput>,
    mass: Option<RetainedNetworkMass>,
    domain: Option<(RationalInterval, RationalInterval, String)>,
    tg: Option<(RationalInterval, String, String)>,
    query: Option<(QuantityInput, RationalInterval, Rational)>,
}

#[derive(Default)]
pub(super) struct Declarations(BTreeMap<String, Pending>);

fn bounds(lo: &str, hi: &str) -> Result<RationalInterval> {
    RationalInterval::new(lo.parse()?, hi.parse()?)
}

fn quantity(fields: &[&str]) -> Result<QuantityInput> {
    let interval = bounds(fields[0], fields[1])?;
    match fields[2] {
        "specification" => QuantityInput::specified(interval, fields[3]),
        "measurement" => QuantityInput::measured(interval, fields[3]),
        "illustrative" => QuantityInput::illustrative(interval, fields[3]),
        "derived" => QuantityInput::derived(interval, fields[3]),
        _ => Err(invalid(
            "plateau quantity kind must be specification, measurement, illustrative or derived",
        )),
    }
}

impl Declarations {
    pub fn parse(&mut self, fields: &[&str]) -> Result<()> {
        let expected = match fields[0] {
            "plateau-state" | "plateau-dry-mass" | "plateau-domain" => 7,
            "plateau-volume" => 6,
            "plateau-tg" => 6,
            "plateau-use" => 9,
            _ => return Err(invalid(format!("unknown plateau row kind {}", fields[0]))),
        };
        count(fields, expected)?;
        if !self.0.contains_key(fields[1]) && self.0.len() == super::MAX_DECLARATIONS {
            return Err(invalid("plateau declarations exceed the 256-card limit"));
        }
        let card = self.0.entry(fields[1].into()).or_default();
        match fields[0] {
            "plateau-state" => set_once(
                &mut card.state,
                StateDeclaration {
                    network: fields[2].into(),
                    after_steps: fields[3].parse().map_err(|_| {
                        invalid("plateau history position must be a nonnegative integer")
                    })?,
                    scope: fields[4].into(),
                    source: fields[5].into(),
                    premise: fields[6].into(),
                },
                "plateau state",
            )?,
            "plateau-volume" => set_once(
                &mut card.volume,
                quantity(&fields[2..6])?,
                "plateau dry volume",
            )?,
            "plateau-dry-mass" => set_once(
                &mut card.mass,
                RetainedNetworkMass::new(quantity(&fields[2..6])?, fields[6].into())?,
                "plateau dry mass",
            )?,
            "plateau-domain" => set_once(
                &mut card.domain,
                (
                    bounds(fields[2], fields[3])?,
                    bounds(fields[4], fields[5])?,
                    fields[6].into(),
                ),
                "plateau applicability",
            )?,
            "plateau-tg" => set_once(
                &mut card.tg,
                (
                    bounds(fields[2], fields[3])?,
                    fields[4].into(),
                    fields[5].into(),
                ),
                "measured plateau Tg",
            )?,
            "plateau-use" => set_once(
                &mut card.query,
                (
                    quantity(&fields[2..6])?,
                    bounds(fields[6], fields[7])?,
                    fields[8].parse()?,
                ),
                "plateau query conditions",
            )?,
            _ => unreachable!(),
        }
        Ok(())
    }

    pub fn finish(self, network: Option<&str>) -> Result<BTreeMap<String, Card>> {
        let mut cards = BTreeMap::new();
        for (id, pending) in self.0 {
            let missing = |field| invalid(format!("plateau card {id} requires {field}"));
            let state = pending.state.ok_or_else(|| missing("plateau-state"))?;
            if Some(state.network.as_str()) != network {
                return Err(invalid(format!(
                    "plateau card {id} requires the matching declared network and bond mapping"
                )));
            }
            let volume = pending.volume.ok_or_else(|| missing("plateau-volume"))?;
            let (temperature, frequency, domain_source) =
                pending.domain.ok_or_else(|| missing("plateau-domain"))?;
            let mut reference = DamagedNetworkReference::new(
                state.network,
                state.after_steps,
                state.scope.clone(),
                state.source,
                state.premise,
                volume,
                temperature,
                frequency,
                domain_source,
            )?;
            if let Some(mass) = pending.mass {
                reference = reference.with_retained_mass(mass);
            }
            let (tg, method, source) = pending.tg.ok_or_else(|| missing("plateau-tg"))?;
            let tg = MeasuredTg::new(
                state.scope.clone(),
                method,
                QuantityInput::measured(tg, source)?,
            )?;
            let (temperature, frequency, margin) =
                pending.query.ok_or_else(|| missing("plateau-use"))?;
            let query =
                PlateauQuery::new(state.scope, temperature, frequency, Some(tg), Some(margin))?;
            reference.validate_query(&query)?;
            cards.insert(id, Card { reference, query });
        }
        Ok(cards)
    }
}

fn quantity_json(value: &QuantityInput, unit: &str) -> String {
    format!(
        "{{\"bounds\":{},\"unit\":{},\"kind\":{},\"source\":{},\"nominal\":{}}}",
        rational_interval_json(value.bounds()),
        string(unit),
        string(&format!("{:?}", value.kind())),
        string(value.source()),
        value
            .nominal()
            .map_or_else(|| "null".into(), |v| string(&v.to_string())),
    )
}

pub(super) fn report_json(report: &HistoryPlateauSolution) -> Result<String> {
    let reference = report.reference();
    let response = report.response();
    let density = response.density();
    let query = response.query();
    let mass = match reference.retained_mass() {
        Some(mass) => format!(
            "{{\"mass_g\":{},\"mapping\":{}}}",
            quantity_json(mass.mass_g(), "g"),
            string(mass.mapping())
        ),
        None => "null".into(),
    };
    let mass_density = density
        .mass_density_kg_m3()
        .map(|value| float_interval_json(value.lo(), value.hi()))
        .transpose()?
        .unwrap_or_else(|| "null".into());
    let mc = match density.strand_molar_mass() {
        StrandMolarMass::Finite(value) => format!(
            "{{\"status\":\"finite\",\"kg_per_mol\":{}}}",
            float_interval_json(value.lo(), value.hi())?
        ),
        StrandMolarMass::NoNetwork => "{\"status\":\"no-network\"}".into(),
        StrandMolarMass::MissingReferenceMass => "{\"status\":\"missing-reference-mass\"}".into(),
        StrandMolarMass::IncludesNoNetwork {
            lower_bound_kg_per_mol,
        } => {
            if !lower_bound_kg_per_mol.is_finite() {
                return Err(invalid("nonfinite strand-mass lower bound"));
            }
            format!(
                "{{\"status\":\"includes-no-network\",\"lower_bound_kg_per_mol\":{lower_bound_kg_per_mol}}}"
            )
        }
    };
    let strand = density.strand_mol_m3();
    let junction = density.junction_mol_m3();
    let phantom = density.phantom_strand_mol_m3();
    let affine_g = response.affine_permanent_shear_pa();
    let phantom_g = response.phantom_permanent_shear_pa();
    Ok(format!(
        concat!(
            "{{\"model\":\"permanent affine and phantom network shear on a declared damaged dry reference\",",
            "\"reference\":{{\"network\":{},\"after_steps\":{},\"state_scope\":{},\"source\":{},\"premise\":{},\"dry_volume_m3\":{},\"retained_dry_mass\":{mass},",
            "\"valid_temperature_k\":{},\"valid_frequency_hz\":{},\"domain_source\":{}}},",
            "\"query\":{{\"scope\":{},\"temperature_k\":{},\"frequency_hz\":{},\"margin_k\":{},\"measured_tg\":{{\"scope\":{},\"method\":{},\"temperature_k\":{}}}}},",
            "\"density\":{{\"strand_mol_m3\":{},\"junction_mol_m3\":{},\"phantom_strand_mol_m3\":{},\"mass_kg_m3\":{mass_density},\"strand_molar_mass\":{mc}}},",
            "\"permanent_shear_pa\":{{\"affine\":{},\"phantom\":{}}},\"network_topology\":{},",
            "\"scope\":\"two conditional permanent shear model members; no full stress curve, trapped entanglement, tack acceptance or lifetime; spread is not a physical uncertainty bound; dry mass is separately declared and not inferred from scission\"}}"
        ),
        string(reference.network()),
        reference.after_steps(),
        string(reference.state_scope()),
        string(reference.source()),
        string(reference.premise()),
        quantity_json(reference.dry_volume_m3(), "m3"),
        rational_interval_json(reference.valid_temperature_k()),
        rational_interval_json(reference.valid_frequency_hz()),
        string(reference.domain_source()),
        string(query.scope()),
        quantity_json(query.use_temperature_k(), "K"),
        rational_interval_json(query.frequency_hz()),
        string(&query.margin_k().to_string()),
        string(query.tg().scope()),
        string(query.tg().method()),
        quantity_json(query.tg().temperature_k(), "K"),
        float_interval_json(strand.lo(), strand.hi())?,
        float_interval_json(junction.lo(), junction.hi())?,
        float_interval_json(phantom.lo(), phantom.hi())?,
        float_interval_json(affine_g.lo(), affine_g.hi())?,
        float_interval_json(phantom_g.lo(), phantom_g.hi())?,
        topology_json(report.scission())?,
        mass = mass,
        mass_density = mass_density,
        mc = mc,
    ))
}
