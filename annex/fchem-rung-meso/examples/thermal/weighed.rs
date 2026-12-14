//! Shared observations and conditional balances for the two weighed recharge reports.
//! Nothing in this projection drives the kinetic model.

#[path = "../../../../crates/fchem-formulation/examples/recipe/weighed/command.rs"]
mod command;

use super::bound_pu::design::{formulation_error, invalid, string};
use super::bound_pu::pu::quantity;
use super::json::sourced_json;
pub(super) use command::Checks;
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::basis::weighed::{ArticleBounds, ArticlePoint};
use fchem_formulation::recipe::weighed::{RestedScan, WeighedLatentInput};
use fchem_rung_meso::pcm_coupled_inventory::weighed::WeighedThermalPoint;
use std::fmt::Write;

/// Parse only the tail after the two paths. Earlier labels may look like flags.
pub(super) fn checks(mut tail: &[String]) -> Result<Checks> {
    let flags = Checks::take(&mut tail);
    if !tail.is_empty() {
        return Err(invalid(
            "expected --weighed-article RECIPE WEIGHING followed by --check-command and --check-co2 at most once each",
        ));
    }
    Ok(flags)
}

fn rest(pair: &RestedScan) -> String {
    let later = &pair.card;
    let protocol = &pair.protocol;
    let heat = &pair.recovery;
    format!(
        concat!(
            r#"{{"observable":"paired core melting heat ratio","origin":"derived","admitted":false,"used_in_prediction":false,"#,
            r#""duration":{},"specimen_temperature":{},"matching_source":{},"conditioning_source":{},"#,
            r#""document_blake3":{},"revision":{},"tier":{},"cycle_index":{},"thermal_history":{},"enthalpy":{},"#,
            r#""reference_indicated_heat":{},"repeat_indicated_heat":{},"repeat_over_reference":{}}}"#
        ),
        quantity(RationalInterval::point(protocol.duration_s), "s"),
        quantity(protocol.temperature_k, "K"),
        string(&protocol.matching_source),
        string(&protocol.conditioning_source),
        string(&later.record().doc_hash().to_hex()),
        string(later.record().revision()),
        string(later.record().tier().display_name()),
        later.scan().cycle_index,
        string(&later.scan().thermal_history),
        sourced_json(later.enthalpy_j_per_g_core(), "J/g-core"),
        quantity(heat.reference_indicated_mj, "mJ"),
        quantity(heat.repeat_indicated_mj, "mJ"),
        quantity(heat.ratio, "1"),
    )
}

pub(super) fn report(
    input: &WeighedLatentInput,
    article: &ArticleBounds,
    selection: Option<(&WeighedThermalPoint, &ArticlePoint)>,
    checks: Checks,
) -> Result<String> {
    let programmed = input
        .feed
        .programmed_g()
        .iter()
        .map(|(name, mass)| format!("{}:\"{mass}\"", string(name)))
        .collect::<Vec<_>>()
        .join(",");
    let mut out = format!(
        concat!(
            r#"{{"programmed_g":{{{}}},"corrected_feed_mass":{},"net_loss":{},"#,
            r#""remainder_fraction":{},"bounds_are_projections":true"#
        ),
        programmed,
        quantity(input.feed.total_g(), "g"),
        quantity(article.net_loss_g, "g"),
        quantity(article.remainder_fraction, "1"),
    );
    if !input.partial_retention.is_empty() {
        let retained = input.partial_retention.iter().map(|(slot, declaration)| {
            format!(
                r#"{{"slot":{},"source":{},"retained_input_fraction":"{}","conditional":true,"retained_mass":{},"outgoing_mass":{}}}"#,
                string(slot), string(&declaration.source), declaration.fraction,
                quantity(article.retained_mass_g[slot], "g"), quantity(article.outgoing_mass_g[slot], "g"),
            )
        }).collect::<Vec<_>>().join(",");
        write!(
            out,
            r#","partial_retention":[{}],"unassigned_loss":{}"#,
            retained,
            quantity(article.unassigned_loss_g, "g")
        )
        .unwrap();
    }
    if let Some((_, point)) = selection {
        write!(
            out,
            r#","selected_net_loss_g":"{}","selected_remainder_fraction":"{}""#,
            point.net_loss_g, point.remainder_fraction
        )
        .unwrap();
        if !input.partial_retention.is_empty() {
            write!(
                out,
                r#","selected_unassigned_loss_g":"{}""#,
                point.unassigned_loss_g
            )
            .unwrap();
        }
    }
    if let Some(pu) = &input.pu {
        let achieved = input
            .feed
            .achieved_pu_index(pu.bound())
            .map_err(formulation_error)?;
        write!(
            out,
            concat!(
                r#","pu":{{"convention":"PU-CONV-1","programmed_mass_index":{},"#,
                r#""achieved_index":{},"active_h_lower_bound_eq":"{}""#
            ),
            quantity(pu.bound().supplied_index(), "index"),
            quantity(achieved.index(), "index"),
            achieved.active_h_lower_bound_eq(),
        )
        .unwrap();
        if let Some(water) = &pu.bound().binding().residual_water_g {
            write!(out, r#","residual_water":{}"#, sourced_json(water, "g")).unwrap();
        }
        if let Some((point, _)) = selection {
            let selected = achieved
                .index_at(&point.indicated_feed_g, point.scale, point.offset_g)
                .map_err(formulation_error)?;
            write!(
                out,
                r#","index_at_selected_weighing":{}"#,
                quantity(selected, "index")
            )
            .unwrap();
        }
        out.push('}');
        if checks.co2 {
            let finished = input.finish_article().map_err(formulation_error)?;
            let check = achieved.check_co2(&finished).map_err(formulation_error)?;
            let minimum = check.minimum().map_err(formulation_error)?;
            write!(out, r#","co2_check":{}"#, command::co2(minimum)).unwrap();
            if let Some((point, _)) = selection {
                let row = check
                    .balance_at(
                        &point.indicated_feed_g,
                        point.indicated_article_g,
                        point.scale,
                        point.offset_g,
                    )
                    .map_err(formulation_error)?;
                write!(
                    out,
                    r#","selected_co2_check":{}"#,
                    command::selected_co2(row)
                )
                .unwrap();
            }
        }
    } else if checks.co2 {
        return Err(formulation_error(command::missing_co2_inputs()));
    }
    if let Some(pair) = &input.repeat {
        write!(out, r#","rest_repeat":{}"#, rest(pair)).unwrap();
    }
    if checks.command {
        out.push_str(&command::render(&input.feed).map_err(formulation_error)?);
    }
    out.push('}');
    Ok(out)
}
