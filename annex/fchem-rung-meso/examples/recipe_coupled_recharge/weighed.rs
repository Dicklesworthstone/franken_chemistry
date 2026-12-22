//! Report the joint weighing selection and the conditional temperature and next-melt history.
use super::{
    capacity_json, capacity_stages_json, coupled, dsc_json, finite_bath, quantity, shares_json,
    sourced_json, stages_json, string,
};
use fchem_elements::codec::document_hash;
use fchem_elements::{RationalInterval, Result};
use fchem_rung_meso::pcm_coupled::{
    CoupledRecharge, CoupledTrace, FiniteBath, FiniteBathStage, FiniteBathTrace,
};
use fchem_rung_meso::pcm_coupled_inventory::weighed::{
    WeighedFiniteBathRecharge, WeighedThermalInventory,
};
use fchem_rung_meso::pcm_inventory::AvailableMeltingCapacity;
use std::collections::BTreeMap;

/// Keep complete trajectories while the counted-observation adapter charges its
/// shared work budget and projects each article onto its own finished mass.
pub(super) enum History {
    Fixed(CoupledRecharge, Vec<AvailableMeltingCapacity>),
    Finite(WeighedFiniteBathRecharge),
}

impl History {
    pub(super) fn run(
        inventory: &WeighedThermalInventory,
        prepared: &coupled::PreparedCoupled,
        receiver: Option<&(FiniteBath, Vec<FiniteBathStage>)>,
    ) -> Result<Self> {
        match receiver {
            Some((bath, stages)) => Ok(Self::Finite(inventory.finite_bath_recharge(
                &prepared.population,
                bath,
                stages,
                prepared.controls,
            )?)),
            None => {
                let (trajectory, capacities) = inventory.coupled_recharge(
                    &prepared.population,
                    &prepared.stages,
                    prepared.controls,
                )?;
                Ok(Self::Fixed(trajectory, capacities))
            }
        }
    }

    pub(super) fn work_evaluations(&self) -> u64 {
        match self {
            Self::Fixed(trajectory, _) => trajectory.final_trace().diagnostics.work_evaluations,
            Self::Finite(result) => {
                result
                    .recharge()
                    .final_trace()
                    .specimen
                    .diagnostics
                    .work_evaluations
            }
        }
    }

    pub(super) fn traces(&self) -> Vec<&CoupledTrace> {
        match self {
            Self::Fixed(trajectory, _) => trajectory.traces().iter().collect(),
            Self::Finite(result) => result
                .recharge()
                .traces()
                .iter()
                .map(|trace| &trace.specimen)
                .collect(),
        }
    }

    pub(super) fn receiver_traces(&self) -> Option<&[FiniteBathTrace]> {
        match self {
            Self::Fixed(_, _) => None,
            Self::Finite(result) => Some(result.recharge().traces()),
        }
    }

    pub(super) fn capacities(&self) -> &[AvailableMeltingCapacity] {
        match self {
            Self::Fixed(_, capacities) => capacities,
            Self::Finite(result) => result.capacities(),
        }
    }

    pub(super) fn report(
        &self,
        recipe: &str,
        weighing: &str,
        inventory: &WeighedThermalInventory,
        growth: &BTreeMap<String, String>,
        checks: super::composition::Checks,
    ) -> Result<String> {
        match self {
            Self::Fixed(trajectory, capacities) => report(
                recipe, weighing, inventory, trajectory, capacities, growth, checks,
            ),
            Self::Finite(result) => report_finite_bath(recipe, weighing, result, growth, checks),
        }
    }
}

pub(super) fn report(
    recipe: &str,
    weighing: &str,
    inventory: &WeighedThermalInventory,
    trajectory: &CoupledRecharge,
    capacities: &[AvailableMeltingCapacity],
    growth: &BTreeMap<String, String>,
    checks: super::composition::Checks,
) -> Result<String> {
    report_history(
        recipe,
        weighing,
        inventory,
        capacities,
        checks,
        "fchem.weighed-article-coupled-recharge.v1",
        "coupled",
        coupled::report(trajectory, growth),
        stages_json(trajectory, capacities),
    )
}

pub(super) fn report_finite_bath(
    recipe: &str,
    weighing: &str,
    result: &WeighedFiniteBathRecharge,
    growth: &BTreeMap<String, String>,
    checks: super::composition::Checks,
) -> Result<String> {
    report_history(
        recipe,
        weighing,
        result.inventory(),
        result.capacities(),
        checks,
        "fchem.weighed-article-finite-bath-recharge.v1",
        "finite_bath",
        finite_bath::report(result.recharge(), growth),
        capacity_stages_json(
            result
                .recharge()
                .traces()
                .iter()
                .map(|trace| &trace.specimen),
            result.capacities(),
        ),
    )
}

#[allow(clippy::too_many_arguments)]
fn report_history(
    recipe: &str,
    weighing: &str,
    inventory: &WeighedThermalInventory,
    capacities: &[AvailableMeltingCapacity],
    checks: super::composition::Checks,
    schema: &str,
    history_field: &str,
    thermal: String,
    stages: String,
) -> Result<String> {
    let input = inventory.input();
    let binding = inventory.binding();
    let material = &binding.melting;
    let point = inventory.point();
    let original = inventory.full_melting();
    let selected = inventory.selected_melting();
    let batches = input.feed.record();
    let readings = point
        .indicated_feed_g
        .iter()
        .map(|(slot, reading)| {
            format!(
                r#"{}:{{"selected_g":{},"indicated_support":{}}}"#,
                string(slot),
                string(&reading.to_string()),
                quantity(batches.indicated_g[slot], "g")
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let last = capacities
        .last()
        .ok_or_else(|| super::invalid("missing coupled stage capacity"))?;
    Ok(format!(
        concat!(
            r#"{{"schema":{},"ok":true,"model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[],"source_documents_verified":false,"#,
            r#""recipe_blake3":{},"weighing_record_blake3":{},"origin":{},"formulation_id":{},"capsule_slot":{},"capsule_id":{},"composition":{},"#,
            r#""weighing":{{"feed_source":{},"calibration_source":{},"article_checkpoint":{},"programmed_total":{},"indicated_article":{},"scale":{},"offset":{},"retained_capsule_source":{},"core_retention_source":{},"melting_enthalpy_transfer":{}}},"#,
            r#""binding":{{"specimen_state":{},"recharge_cycle_index":{},"melting_transfer":{},"crystallization_transfer":{},"sensible_capacity_assumption":{},"class_melting_shares":[{}]}},"#,
            r#""melting_dsc":{},"crystallization_dsc":{},"specific_sensible_capacity":{},"#,
            r#""selected_realization":{{"source":{},"uncertainty_propagated_through_thermal_history":false,"feed_readings":{{{}}},"scale":{},"offset_g":{},"indicated_article_g":{},"capsule_core_share":{},"crystallization_j_per_g_core":{},"sensible_j_per_g_k":{},"article_mass_g":{},"core_mass_g":{}}},"#,
            r#""original_inventory":{{"capsule_core_share":{},"article_mass":{},"core_mass":{},"core_fraction":{},"full_melting":{},"full_melting_per_finished_mass":{},"full_crystallization":{},"full_crystallization_per_finished_mass":{}}},"#,
            r#""selected_inventory":{{"crystallization_energy":{},"sensible_capacity":{},"full_melting":{},"full_melting_per_finished_mass":{}}},"#,
            r#"{}:{},"stage_capacities":[{}],"final_next_melt_capacity":{},"capsule_integrity":"unidentified","retention_is_a_sourced_assumption":true}}"#
        ),
        string(schema),
        string(&document_hash(recipe).to_hex()),
        string(&document_hash(weighing).to_hex()),
        string(&input.origin),
        string(&input.compiled.id().display()),
        string(&material.capsule_slot),
        string(&material.expected_capsule.display()),
        super::composition::report(
            input,
            inventory.article_bounds(),
            Some((point, inventory.article_point())),
            checks,
        )?,
        string(&batches.source),
        string(&batches.calibration.source),
        string(&input.article.source),
        quantity(RationalInterval::point(batches.programmed_total_g), "g"),
        quantity(input.article.indicated_g, "g"),
        quantity(batches.calibration.scale, "1"),
        quantity(batches.calibration.offset_g, "g"),
        string(&input.article.retained_slots[&material.capsule_slot]),
        string(&input.transfer.core_retention_source),
        string(&input.transfer.enthalpy_transfer_source),
        string(&material.specimen_state),
        material.recharge_cycle_index,
        string(&material.transfer_assumption),
        string(&binding.crystallization_transfer_assumption),
        string(&binding.sensible_capacity_assumption),
        shares_json(&binding.class_melting_shares),
        dsc_json(&input.card)?,
        dsc_json(inventory.crystallization_card())?,
        sourced_json(inventory.specific_sensible_capacity(), "J/(g K)"),
        string(&point.source),
        readings,
        string(&point.scale.to_string()),
        string(&point.offset_g.to_string()),
        string(&point.indicated_article_g.to_string()),
        string(&point.capsule_core_share.to_string()),
        string(&point.crystallization_j_per_g_core.to_string()),
        string(&point.sensible_j_per_g_k.to_string()),
        string(&inventory.article_point().article_mass_g.to_string()),
        string(&inventory.core_mass_g().to_string()),
        quantity(inventory.core_share_support(), "1"),
        quantity(inventory.article_bounds().article_mass_g, "g"),
        quantity(original.core_mass_g, "g"),
        quantity(original.core_fraction, "1"),
        quantity(original.total_j, "J"),
        quantity(original.per_finished_g_j, "J/g-final-article"),
        quantity(inventory.full_crystallization().total_j, "J"),
        quantity(
            inventory.full_crystallization().per_finished_g_j,
            "J/g-final-article"
        ),
        sourced_json(inventory.crystallization_energy_j(), "J"),
        sourced_json(inventory.sensible_capacity_j_k(), "J/K"),
        quantity(selected.total_batch_j, "J"),
        quantity(selected.per_final_g_j, "J/g-final-article"),
        string(history_field),
        thermal,
        stages,
        capacity_json(last)
    ))
}
