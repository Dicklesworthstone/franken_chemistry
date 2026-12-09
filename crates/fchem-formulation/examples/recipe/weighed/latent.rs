//! Report the core scan and its contribution to the whole finished article.
use super::{quantity, rational, string};
use fchem_formulation::basis::pcm_budget::trace::{DscTail, HeatFlowSign};
use fchem_formulation::basis::weighed::WeighedArticle;
use fchem_formulation::recipe::weighed::ArticleCalorimetry;
use fchem_formulation::{DscBranch, FormulationResult, FormulationSpec};

fn branch_name(branch: DscBranch) -> &'static str {
    match branch {
        DscBranch::Melting => "melting",
        DscBranch::Crystallization => "crystallization",
    }
}

pub(super) fn render(input: &ArticleCalorimetry, spec: &FormulationSpec, article: &WeighedArticle<'_>)
    -> FormulationResult<String>
{
    let ArticleCalorimetry { transfer, card, repeat } = input;
    let capacity = article.intact_core_capacity(spec, transfer, card)?;
    let ingredient = spec.slots()[&transfer.capsule_slot].ingredient();
    let fchem_formulation::IngredientRef::PcmSubassembly { core_mass_fraction, .. } = ingredient else {
        unreachable!("intact_core_capacity checked the capsule identity")
    };
    let core_id = card.core().id().display();
    let source = card.enthalpy_j_per_g_core().source();
    let enthalpy = card.enthalpy_j_per_g_core().bounds();
    let document = format!("blake3:{}", card.record().doc_hash().to_hex());
    let revision = card.record().revision();
    let tier_text = card.record().tier().display_name();
    let scan_branch = branch_name(card.scan().branch);
    let requested = branch_name(transfer.branch);
    let extraction = extraction_json(card);
    let recovery = repeat.as_ref().map(|pair| {
        let later = &pair.card;
        format!(
            concat!(
                r#","rest_repeat":{{"observable":"paired core melting heat ratio","origin":"derived","admitted":false,"#,
                r#""duration":{},"specimen_temperature":{},"matching_source":{},"conditioning_source":{},"#,
                r#""cycle_index":{},"thermal_history":{},"source":{},"document_blake3":{},"revision":{},"tier":{},"#,
                r#""reference_indicated_heat":{},"repeat_indicated_heat":{},"repeat_over_reference":{}{} }}"#
            ),
            quantity(fchem_formulation::RationalInterval::point(pair.protocol.duration_s), "s"),
            quantity(pair.protocol.temperature_k, "K"), string(&pair.protocol.matching_source),
            string(&pair.protocol.conditioning_source), later.scan().cycle_index,
            string(&later.scan().thermal_history), string(later.enthalpy_j_per_g_core().source()),
            string(&format!("blake3:{}", later.record().doc_hash().to_hex())),
            string(later.record().revision()), string(later.record().tier().display_name()),
            quantity(pair.recovery.reference_indicated_mj, "mJ"), quantity(pair.recovery.repeat_indicated_mj, "mJ"),
            quantity(pair.recovery.ratio, "1"), extraction_json(later),
        )
    }).unwrap_or_default();
    Ok(format!(
        concat!(
            r#","latent_capacity":{{"status":"Estimated","authority":"unadmitted","grants":[],"#,
            r#""observable":"full-transition heat magnitude of retained capsule slot","capsule_slot":{},"#,
            r#""core_ingredient_id":{},"branch":{},"core_retention_source":{},"enthalpy_transfer_source":{},"#,
            r#""core_mass_fraction_in_capsule":{},"dsc":{{"basis":"J/g-core","source":{},"enthalpy":{},"#,
            r#""document_blake3":{},"revision":{},"tier":{},"branch":{},"scan_rate_k_per_min":"{}","cycle_index":{},"thermal_history":{}{}}},"#,
            r#""retained_core_mass":{},"core_fraction_in_article":{},"total":{},"per_finished_mass":{}{}}}"#
        ),
        string(&transfer.capsule_slot), string(&core_id), string(requested),
        string(&transfer.core_retention_source), string(&transfer.enthalpy_transfer_source),
        quantity(*core_mass_fraction, "1"), string(source), quantity(enthalpy, "J/g-core"),
        string(&document), string(revision), string(tier_text), string(scan_branch),
        card.scan().scan_rate_k_per_min, card.scan().cycle_index, string(&card.scan().thermal_history), extraction,
        quantity(capacity.core_mass_g, "g"), quantity(capacity.core_fraction, "1"),
        quantity(capacity.total_j, "J/article"), quantity(capacity.per_finished_g_j, "J/g-finished-article"), recovery,
    ))
}

fn extraction_json(card: &fchem_formulation::CoreDscCard) -> String {
    card.extraction().map(|(trace, budget)| {
        let (method, parameter, tail_source, endpoint) = match trace.tail.as_ref().expect("integrated scan has tail support") {
            DscTail::Bounded { indicated_mj, source } =>
                ("bounded", quantity(*indicated_mj, "mJ"), source, String::new()),
            DscTail::FirstOrderReturn { tau_s, source } =>
                ("first-order-return", quantity(*tau_s, "s"), source,
                 format!(r#","terminal_correction":{}"#, quantity(fchem_formulation::RationalInterval::point(fchem_formulation::Rational::ZERO), "mW"))),
            DscTail::FirstOrderReturnWithEndpointError { tau_s, terminal_correction_mw, source } =>
                ("first-order-return", quantity(*tau_s, "s"), source,
                 format!(r#","terminal_correction":{}"#, quantity(*terminal_correction_mw, "mW"))),
        };
        let sign = match trace.sign {
            HeatFlowSign::EndothermPositive => "endotherm-positive",
            HeatFlowSign::ExothermPositive => "exotherm-positive",
        };
        format!(
            concat!(
                r#","extraction":{{"origin":"derived","method":"signed-piecewise-linear","samples":{},"#,
                r#""start_s":{},"end_s":{},"sign_convention":{},"sample_mass":{},"correction_gain":{},"#,
                r#""reduction_source":{},"trapezoid_mj":{},"window_correction":{},"window":{},"#,
                r#""tail_method":{},"tail_parameter":{},"tail_source":{}{},"omitted":{},"full":{}}}"#
            ),
            trace.samples.len(), rational(trace.samples[0].time_s),
            rational(trace.samples[trace.samples.len() - 1].time_s), string(sign),
            quantity(trace.sample_mass_mg, "mg"), quantity(trace.correction_gain, "1"),
            string(&trace.reduction_source), rational(budget.trapezoid_mj), quantity(trace.window_correction_mj, "mJ"),
            quantity(budget.window_j_per_g, "J/g-core"), string(method), parameter, string(tail_source), endpoint,
            quantity(budget.omitted_j_per_g, "J/g-core"), quantity(budget.full_j_per_g, "J/g-core"),
        )
    }).unwrap_or_default()
}
