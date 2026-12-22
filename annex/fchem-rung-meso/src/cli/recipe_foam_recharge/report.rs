//! Complete recipe and source record beside the conditional population result.

use super::PreparedRecharge;
use super::bound_pu::design::{string, strings};
use super::bound_pu::pu::quantity;
use super::json::{interval_json, sourced_json};
use fchem_elements::{RationalInterval, Result};
use fchem_rung_meso::pcm_inventory::AvailableMeltingCapacity;
use fchem_rung_meso::pcm_population::{GrowthLaw, HazardCard, ThermalReduction};

fn growth_json(growth: &GrowthLaw, declaration: &str) -> String {
    match growth {
        GrowthLaw::Instantaneous => format!(
            r#"{{"kind":"instantaneous","declaration":{}}}"#,
            string(declaration),
        ),
        GrowthLaw::Linear {
            duration_s,
            valid_temperature_k,
        } => format!(
            r#"{{"kind":"linear","duration":{},"temperature_domain":{},"declaration":{}}}"#,
            sourced_json(duration_s, "s"),
            quantity(*valid_temperature_k, "K"),
            string(duration_s.source()),
        ),
    }
}

fn hazard_json(card: &HazardCard) -> String {
    format!(
        r#"{{"reference_radius_m":{},"volume_rate":{},"surface_rate":{},"nucleant_rate":{},"temperature_domain":{},"radius_domain":{}}}"#,
        string(&card.reference_radius_m().to_string()),
        sourced_json(card.volume_at_reference_per_s(), "1/s"),
        sourced_json(card.surface_at_reference_per_s(), "1/s"),
        sourced_json(card.nucleant_per_s(), "1/s"),
        quantity(card.valid_temperature_k(), "K"),
        quantity(card.valid_radius_m(), "m"),
    )
}

pub(super) fn thermal_json(thermal: &ThermalReduction) -> String {
    format!(
        r#"{{"driving_temperature":{},"temperature_domain":{},"cumulative_hold_domain":{},"feedback_ratio":{},"relaxation_ratio":{},"max_feedback_ratio":{},"max_relaxation_ratio":{},"declaration":{}}}"#,
        string(thermal.driving_temperature().as_str()),
        quantity(thermal.temperature_k(), "K"),
        quantity(thermal.hold_s(), "s"),
        sourced_json(thermal.feedback_ratio(), "1"),
        sourced_json(thermal.relaxation_ratio(), "1"),
        string(&thermal.max_feedback_ratio().to_string()),
        string(&thermal.max_relaxation_ratio().to_string()),
        string(thermal.declaration()),
    )
}

pub(super) fn capacity_json(capacity: &AvailableMeltingCapacity) -> String {
    format!(
        r#"{{"available_total":{},"available_per_final_mass":{},"unrecharged_total":{},"unrecharged_per_final_mass":{},"capacity_balance_residual":{}}}"#,
        interval_json(capacity.available_total_j, "J"),
        interval_json(capacity.available_j_per_final_g, "J/g-final-article"),
        interval_json(capacity.unrecharged_total_j, "J"),
        interval_json(capacity.unrecharged_j_per_final_g, "J/g-final-article"),
        interval_json(capacity.capacity_balance_residual_j, "J"),
    )
}

pub(super) fn history_json(
    recharge: &fchem_rung_meso::pcm_history::HistoryRecharge,
    capacities: &[AvailableMeltingCapacity],
    full_total_j: RationalInterval,
    declarations: &std::collections::BTreeMap<String, String>,
) -> Result<(String, String)> {
    let population = recharge.population().classes().iter().map(|class| {
        let full_class = full_total_j.checked_mul(RationalInterval::point(class.latent_share()))?;
        Ok(format!(
            r#"{{"name":{},"latent_capacity_share":{},"full_melting_capacity":{},"radius":{},"state":{},"initial_hazard_card":{},"growth":{}}}"#,
            string(class.name()), string(&class.latent_share().to_string()), quantity(full_class, "J"),
            sourced_json(class.radius_m(), "m"), string(class.state()), hazard_json(class.hazard()),
            growth_json(class.growth(), &declarations[class.name()]),
        ))
    }).collect::<Result<Vec<_>>>()?;
    let stages = recharge.segments().iter().zip(recharge.traces()).zip(capacities).map(|((stage, trace), capacity)| {
        let cards = stage.classes().iter().map(|(name, card)| format!(
            r#"{{"name":{},"hazard_card":{},"growth":{}}}"#,
            string(name), hazard_json(card.hazard()), growth_json(card.growth(), &declarations[name]),
        )).collect::<Vec<_>>();
        let classes = trace.classes.iter().map(|class| format!(
            r#"{{"name":{},"hazard":{},"cumulative_hazard":{},"survival":{},"crystallized_fraction":{},"uncrystallized_fraction":{}}}"#,
            string(&class.name), quantity(class.hazard_per_s, "1/s"), quantity(class.cumulative_hazard, "1"),
            interval_json(class.survival, "1"), interval_json(class.crystallized_fraction, "1"),
            interval_json(class.uncrystallized_fraction, "1"),
        )).collect::<Vec<_>>();
        format!(
            concat!(
                r#"{{"label":{},"duration":{},"temperature":{},"class_cards":[{}],"#,
                r#""trace":{{"elapsed_s":{},"classes":[{}],"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{},"next_melt_capacity":{}}}}}"#
            ),
            string(stage.label()), sourced_json(stage.duration_s(), "s"), sourced_json(stage.temperature_k(), "K"),
            cards.join(","), string(&trace.elapsed_s.to_string()), classes.join(","),
            interval_json(trace.recovered_fraction, "1"), interval_json(trace.uncrystallized_fraction, "1"),
            interval_json(trace.never_nucleated_fraction, "1"), capacity_json(capacity),
        )
    }).collect::<Vec<_>>();
    Ok((population.join(","), stages.join(",")))
}

pub(super) fn output_json(prepared: &PreparedRecharge) -> Result<String> {
    let result = &prepared.result;
    let inventory = result.inventory();
    let binding = inventory.binding();
    let full = inventory.full_melting_budget();
    let composition = inventory.composition();
    let (population, stages) = history_json(
        result.recharge(),
        result.capacities(),
        full.total_batch_j,
        &prepared.growth_declarations,
    )?;
    let final_trace = result.recharge().final_trace();
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.recipe-foam-recharge.v1","ok":true,"authority":"unadmitted","admitted":false,"model_status":"Estimated","grants":[],"#,
            r#""scope":"conditional recipe-bound prescribed-history recharge","physical_recharge_claim":"Indeterminate","source_documents_verified":false,"#,
            r#""foam":{},"population_binding":{{"formulation_id":{},"capsule_slot":{},"capsule_id":{},"reference_dsc_document":{},"reference_dsc_revision":{},"reference_scan_cycle":{},"recharge_cycle":{},"specimen_state":{},"transfer_assumption":{}}},"#,
            r#""inventory":{{"basis":"final article after declared CO2 loss","feed_mass":{},"capsule_mass":{},"capsule_core_share":{},"final_article_mass":{},"full_melting_capacity":{},"full_melting_capacity_per_final_mass":{}}},"#,
            r#""model":{{"assumptions":{},"numerical_method":"exact cumulative rational hazards; outward attenuation and carried-cohort growth convolution","thermal_reduction":{}}},"#,
            r#""population":[{}],"stages":[{}],"#,
            r#""final":{{"elapsed_s":{},"recovered_latent_fraction":{},"uncrystallized_latent_fraction":{},"never_nucleated_latent_fraction":{},"next_melt_capacity":{}}},"#,
            r#""heterogeneity":{{"quenched_single_cycle_mean":{},"annealed_single_cycle_mean":{},"cycle_correlation":"unidentified"}},"#,
            r#""capsule_state":{{"intact_shell_number_fraction":{},"intact_shell_core_mass_fraction":{},"retained_core_reservoirs":null,"integrity_status":"unidentified","conserved_core_is_a_model_assumption":true}},"#,
            r#""scope_limits":{{"measured_hold_validation":false,"heat_flow_prediction":false,"cooling_duration_forecast":false,"cycling_durability_prediction":false,"scalar_reduction_admitted":false,"product_prediction":false}}}}"#
        ),
        prepared.foam.output,
        string(&binding.expected_formulation.display()), string(&binding.capsule_slot), string(&binding.expected_capsule.display()),
        string(&binding.reference_dsc.doc_hash().to_hex()), string(binding.reference_dsc.revision()),
        binding.reference_scan.cycle_index, binding.recharge_cycle_index, string(&binding.specimen_state), string(&binding.transfer_assumption),
        quantity(RationalInterval::point(composition.feed_mass_g()), "g"),
        quantity(RationalInterval::point(composition.capsule_mass_g()), "g"),
        quantity(composition.capsule_core_share(), "1"), quantity(composition.marginals()?.final_mass_g, "g"),
        quantity(full.total_batch_j, "J"), quantity(full.per_final_g_j, "J/g-final-article"),
        strings([
            "one complete initial remelt; no remelting, leakage, damage or class changes within the history",
            "class shares partition the full melting capacity of the one identified conserved capsule stream; they are not capsule number fractions",
            "the melting DSC reference applies to every class and to the declared recharge cycle only under the explicit transfer assumption",
            "per-stage sourced hazard cards cover the entire declared temperature and radius support; no interpolation or implicit missing contribution",
            "each finite-growth class carries fractional progress through all stages using its sourced duration at each stage",
            "the declared thermal reduction bounds cover the whole history and every stage transition at the actual operating boundary",
            "available next-melt capacity excludes sensible heat; its balance is bookkeeping, not a comparison with a crystallization DSC exotherm",
            "joint recipe and gas-loss inputs remain shared; displayed marginal intervals must not be recombined as independent physical states",
            "source kinds are caller declarations; measurements and thermal-reduction assertions are not authenticated by this command",
        ].into_iter()),
        thermal_json(inventory.population().thermal()), population, stages,
        string(&final_trace.elapsed_s.to_string()), interval_json(final_trace.recovered_fraction, "1"),
        interval_json(final_trace.uncrystallized_fraction, "1"), interval_json(final_trace.never_nucleated_fraction, "1"),
        capacity_json(result.final_capacity()), interval_json(final_trace.recovered_fraction, "1"), interval_json(final_trace.recovered_fraction, "1"),
        quantity(result.recharge().intact_shell_identified_set(), "1"), quantity(result.recharge().intact_shell_identified_set(), "1"),
    ))
}

pub(super) fn help_json() -> String {
    format!(
        r#"{{"schema":"fchem.recipe-foam-recharge.help.v1","ok":true,"scope":"explicit sourced recipe, population and chronological history; no fixture defaults","options":{},"notes":{},"foam":{}}}"#,
        strings([
            "--population-binding CAPSULE_SLOT EXPECTED_CAPSULE_ID RECHARGE_CYCLE SPECIMEN_STATE MELTING_CAPACITY_TRANSFER_ASSUMPTION",
            "--class NAME LATENT_CAPACITY_SHARE RADIUS_LO_M RADIUS_HI_M KIND SOURCE STATE (repeatable; exact positive shares sum to one)",
            "--growth-linear CLASS SECONDS_LO SECONDS_HI KIND SOURCE TEMP_LO_K TEMP_HI_K (default finite law for this class)",
            "--stage-growth-linear STAGE CLASS SECONDS_LO SECONDS_HI KIND SOURCE TEMP_LO_K TEMP_HI_K (override for one stage/class with carried progress)",
            "--growth-instantaneous CLASS APPROXIMATION_SOURCE (alternative to finite growth, explicit for each class)",
            "--stage LABEL SECONDS_LO SECONDS_HI KIND SOURCE TEMP_LO_K TEMP_HI_K KIND SOURCE (repeatable in chronological order; duration bounds must be equal and positive)",
            "--hazard STAGE CLASS REFERENCE_RADIUS_M TEMP_LO_K TEMP_HI_K RADIUS_LO_M RADIUS_HI_M VOLUME_LO_PER_S VOLUME_HI_PER_S KIND SOURCE SURFACE_LO_PER_S SURFACE_HI_PER_S KIND SOURCE NUCLEANT_LO_PER_S NUCLEANT_HI_PER_S KIND SOURCE (exactly one per stage/class)",
            "--thermal-reduction furnace|pan|matrix|shell|core TEMP_LO_K TEMP_HI_K CUMULATIVE_SECONDS_LO CUMULATIVE_SECONDS_HI MAX_FEEDBACK MAX_RELAXATION DECLARATION (one declared envelope for the whole history, including transitions)",
            "--feedback-ratio LO HI KIND SOURCE",
            "--relaxation-ratio LO HI KIND SOURCE",
            "--weighed-article RECIPE.toml WEIGHING.toml [--check-command] [--check-co2] (final group, either file may be - for stdin, uses the article melting DSC transfer)",
            "--check-co2 requires [pu] and bounds batch loss beyond water-derived CO2. Zero is inconclusive.",
            "--check-command tests exact agreement with all programmed feed masses under one shared calibration. It leaves the recharge prediction unchanged.",
            "--foam FOAM_ARGUMENTS --bound-pu --recipe FILE RECIPE_BINDING_ARGUMENTS (same shared recipe/foam grammar, with a matching full-transition --core-dsc melting card)",
        ].into_iter()),
        strings([
            "KIND is specification, measurement or illustrative; each physical quantity retains its own declared source and complete interval.",
            "EXPECTED_CAPSULE_ID is the complete core/shell/core-share ingredient identity from the compiled recipe; stale material bindings refuse.",
            "All stages share the explicit thermal-reduction envelope. Source cards must cover every queried temperature and cumulative duration.",
            "Point selections and correlated latent segments refuse because this consumer cannot yet preserve their extra conditioning.",
            "One melting reference is transferred to all classes under the supplied assumption; integrity, heat-flow performance and cycling durability remain unadmitted.",
            "Input envelope: at most 4096 arguments, 2048 bytes per argument and 256 KiB total; at most 256 classes, 64 stages and 4096 class-stage cells.",
        ].into_iter()),
        super::foam::help_json(),
    )
}
