//! Shared recipe-bound network declarations and provenance for model consumers.

use std::collections::BTreeMap;

use super::bound_pu::design::{invalid, missing, string, take};
use super::bound_pu::pu::{origin, quantity};
use super::bound_pu::{set_once, sourced};
use fchem_elements::{Rational, Result};
use fchem_formulation::{BoundPuBalance, QuantityInput};
use fchem_rung_network::bound::{
    BoundNetwork, FunctionalityBin, FunctionalityProfile, NetworkBinding, WaterNetworkModel,
    compile_bound_network, compile_bound_network_at_nominals,
};

pub const HELP: &[&str] = &[
    "--conversion LOW HIGH KIND SOURCE (fraction of active-H groups reacted)",
    "--functionality SLOT F SOURCE (uniform functionality)",
    "--functionality-mixture SLOT COUNT SOURCE [F NUMBER_FRACTION MASS_FRACTION]...",
    "--select-equivalents SLOT EQ (required for each ranged PU capacity unless using --select-nominals)",
    "--select-nominals (use labelled assay nominals for the whole physical batch, no midpoint or moisture inference)",
    "--residual-water SLOT GRAMS (water already inside that ingredient; ranged residual-water support requires explicit attribution, including a selected zero)",
    "--water-network bifunctional-linker (required for positive participating water)",
];

/// A consumer chooses its own output and transport/mechanics flags; these
/// declarations always bind the same physical PU slot accounts.
#[derive(Default)]
pub struct NetworkArgs {
    conversion: Option<QuantityInput>,
    water_model: Option<WaterNetworkModel>,
    functionality: BTreeMap<String, FunctionalityProfile>,
    selected_equivalents: BTreeMap<String, Rational>,
    nominals: Option<()>,
    moisture: BTreeMap<String, Rational>,
}

fn insert<T>(map: &mut BTreeMap<String, T>, name: &str, value: T) -> Result<()> {
    if map.insert(name.to_owned(), value).is_some() {
        return Err(invalid(format!("duplicate input for slot {name:?}")));
    }
    Ok(())
}

impl NetworkArgs {
    /// The caller consumed the flag. Unknown options leave the builder and
    /// cursor untouched, including a source value that happens to look like a flag.
    pub fn consume(
        &mut self,
        flag: &str,
        arguments: &[String],
        cursor: &mut usize,
    ) -> Result<bool> {
        match flag {
            "--conversion" => set_once(
                &mut self.conversion,
                sourced(take(arguments, cursor, 4, flag)?)?,
                flag,
            )?,
            "--functionality" => {
                let fields = take(arguments, cursor, 3, flag)?;
                let count = fields[1]
                    .parse()
                    .map_err(|_| invalid("functionality must be an integer in 0..=64"))?;
                insert(
                    &mut self.functionality,
                    &fields[0],
                    FunctionalityProfile::uniform(count, &fields[2])?,
                )?;
            }
            "--functionality-mixture" => {
                let fields = take(arguments, cursor, 3, flag)?;
                let count = fields[1]
                    .parse::<usize>()
                    .map_err(|_| invalid("bin count must be in 1..=65"))?;
                if !(1..=65).contains(&count) {
                    return Err(invalid("bin count must be in 1..=65"));
                }
                let bins = take(arguments, cursor, count * 3, flag)?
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
                    &mut self.functionality,
                    &fields[0],
                    FunctionalityProfile::new(bins, &fields[2])?,
                )?;
            }
            "--select-nominals" => set_once(&mut self.nominals, (), flag)?,
            "--select-equivalents" | "--residual-water" => {
                let fields = take(arguments, cursor, 2, flag)?;
                let map = if flag == "--select-equivalents" {
                    &mut self.selected_equivalents
                } else {
                    &mut self.moisture
                };
                insert(map, &fields[0], fields[1].parse()?)?;
            }
            "--water-network" => {
                if take(arguments, cursor, 1, flag)?[0] != "bifunctional-linker" {
                    return Err(invalid(
                        "supported water network model is bifunctional-linker",
                    ));
                }
                set_once(
                    &mut self.water_model,
                    WaterNetworkModel::BifunctionalLinker,
                    flag,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn finish(self) -> Result<NetworkRequest> {
        if self.nominals.is_some() && !self.selected_equivalents.is_empty() {
            return Err(invalid(
                "--select-nominals conflicts with --select-equivalents",
            ));
        }
        Ok(NetworkRequest {
            nominals: self.nominals.is_some(),
            binding: NetworkBinding {
                functionality: self.functionality,
                selected_equivalents: self.selected_equivalents,
                residual_water_by_slot_g: self.moisture,
                water_model: self.water_model,
                conversion_a: self.conversion.ok_or_else(|| missing("--conversion"))?,
            },
        })
    }
}

pub struct NetworkRequest {
    binding: NetworkBinding,
    nominals: bool,
}

impl NetworkRequest {
    pub fn compile(&self, pu: &BoundPuBalance) -> Result<BoundNetwork> {
        if self.nominals {
            compile_bound_network_at_nominals(pu, &self.binding)
        } else {
            compile_bound_network(pu, &self.binding)
        }
    }
}

pub fn exact_map(map: &BTreeMap<String, Rational>) -> String {
    let entries = map
        .iter()
        .map(|(key, value)| format!("{}:{}", string(key), string(&value.to_string())))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{entries}}}")
}

pub fn sourced_json(input: &QuantityInput, unit: &str) -> String {
    format!(
        r#"{{"quantity":{},"origin":{},"source":{}}}"#,
        quantity(input.bounds(), unit),
        string(origin(input.kind())),
        string(input.source()),
    )
}

/// Keep every selected equivalent, functionality population, moisture account,
/// excluded mass and original source attached to downstream model results.
pub fn binding_json(bound: &BoundNetwork) -> String {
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
            r#""attributed_residual_water_g":{},{}"selected_equivalents":{},"functionality_profiles":{{{}}},"populations":[{}],"conversion_a":{}}}"#
        ),
        bound.input().total_mass_g(),
        exact_map(bound.excluded_mass_g()),
        bound.water_mass_g(),
        bound
            .binding()
            .water_model
            .map_or_else(|| "null".into(), |_| string("bifunctional-linker")),
        exact_map(&bound.binding().residual_water_by_slot_g),
        if bound.used_labelled_nominals() {
            r#""equivalent_selection":"labelled-assay-nominals","#
        } else {
            ""
        },
        exact_map(bound.selected_equivalents()),
        profiles,
        populations,
        sourced_json(bound.input().conversion_a(), "1"),
    )
}
