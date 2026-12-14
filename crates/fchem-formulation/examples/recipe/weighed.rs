//! Read a batch record independently of the immutable recipe document.
#[path = "weighed/article.rs"]
mod article;
#[path = "weighed/command.rs"]
mod command;
#[path = "weighed/latent.rs"]
mod latent;
#[path = "weighed/point.rs"]
mod point;
#[path = "weighed/sample.rs"]
mod sample;

pub(super) use command::Checks;
pub(super) use point::Selection;

use super::report::{quantity, rational, string};
use fchem_formulation::basis::FEED;
use fchem_formulation::basis::weighed::{ExpressionClassCertificate, WeighedFeed};
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use fchem_formulation::{BasisStep, FormulationResult, RecipeDecl};

// Each derived basis supplies only the member set. The denominator stays the
// entire dispensed feed, even for groups that overlap (e.g. solids and package A).
fn normalization(feed: &WeighedFeed, groups: &[&BasisStep]) -> FormulationResult<String> {
    let map = feed.joint_support().normalization()?;
    let (ExpressionClassCertificate::AffineOverPositiveAffine { offset_over_scale }, proof) =
        map.certificate();
    let mut rows = Vec::new();
    for step in groups {
        let receipt = map.enclose(&step.members)?;
        let share = receipt.projection();
        let members = receipt
            .members()
            .iter()
            .map(|s| string(s))
            .collect::<Vec<_>>()
            .join(",");
        rows.push(format!(
            r#"{{"group":{},"members":[{}],"feed_fraction":{},"residual_gap":{}}}"#,
            string(&step.basis),
            members,
            quantity(share.bounds, "1"),
            rational(share.residual_gap)
        ));
    }
    Ok(format!(
        concat!(
            r#"{{"class":"AffineOverPositiveAffine","offset_over_scale":{},"#,
            r#""total_over_scale_min_g":{},"groups":[{}]}}"#
        ),
        quantity(offset_over_scale, "g"),
        rational(proof.minimum()),
        rows.join(",")
    ))
}

pub(super) fn report(
    recipe_text: &str,
    record_text: &str,
    selection: Selection<'_>,
    checks: Checks,
) -> FormulationResult<String> {
    let declared = RecipeDecl::from_toml(recipe_text)?;
    let WeighedBatchInput {
        compiled,
        origin,
        feed,
        pu,
        article,
    } = WeighedBatchInput::from_toml(&declared, record_text)?;
    let spec = &compiled;
    let record = feed.record();
    let groups: Vec<_> = spec.steps().iter().filter(|s| s.basis != FEED).collect();
    let mut slots = Vec::new();
    for (name, fraction) in feed.fraction_bounds()? {
        slots.push(format!(
            "{{\"slot\":{},\"programmed_g\":{},\"indicated\":{},\"fraction_projection\":{}}}",
            string(&name),
            rational(feed.programmed_g()[&name]),
            quantity(record.indicated_g[&name], "g"),
            quantity(fraction, "1"),
        ));
    }
    let finished = article
        .map(|input| {
            feed.finish_article(input.record)
                .map(|article| (article, input.latent))
        })
        .transpose()?;
    let achieved = pu
        .as_ref()
        .map(|batch| feed.achieved_pu_index(batch.bound()))
        .transpose()?;
    let article_json = match &finished {
        Some((article, scan)) => {
            let latent = scan
                .as_ref()
                .map(|scan| latent::render(scan, spec, article))
                .transpose()?
                .unwrap_or_default();
            article::render(article, &latent)
        }
        None => String::new(),
    };
    let pu_json = match &achieved {
        Some(achieved) => {
            format!(
                concat!(
                    ",\"pu\":{{\"method\":\"shared-calibration-linear-fractional-extrema\",",
                    "\"convention\":\"PU-CONV-1\",\"programmed_mass_index\":{},",
                    "\"achieved_index\":{},\"active_h_lower_bound_eq\":{},\"residual_gap\":\"0\"}}"
                ),
                quantity(achieved.chemistry().supplied_index(), "index"),
                quantity(achieved.index(), "index"),
                rational(achieved.active_h_lower_bound_eq()),
            )
        }
        None => String::new(),
    };
    let article = finished.as_ref().map(|(a, _)| a);
    let co2 = if checks.co2 {
        let (pu, article) = achieved
            .as_ref()
            .zip(article)
            .ok_or_else(command::missing_co2_inputs)?;
        Some(pu.check_co2(article)?)
    } else {
        None
    };
    let co2_json = match &co2 {
        Some(check) => format!(r#","co2_check":{}"#, command::co2(check.minimum()?)),
        None => String::new(),
    };
    let command_json = if checks.command {
        command::render(&feed)?
    } else {
        String::new()
    };
    let digest = fchem_elements::codec::document_hash(record_text).to_hex();
    let recipe_digest = fchem_elements::codec::document_hash(recipe_text).to_hex();
    let prefix = format!(
        concat!(
            "{{\"schema\":\"fchem.weighed-feed.v1\",\"ok\":true,\"admitted\":false,",
            "\"basis\":\"dispensed-feed\",\"origin\":{},\"source\":{},\"formulation_id\":{},",
            "\"recipe_blake3\":{},\"weighing_record_blake3\":{},",
            "\"calibration\":{{\"source\":{},\"scale\":{},\"offset\":{}}},",
            "\"support\":\"one shared scale and offset; box of net indications\",",
            "\"method\":\"exact-monotone-ratio-extrema\",\"residual_gap\":\"0\",",
            "\"corrected_total\":{},\"normalization\":{},\"slots\":[{}]{}{}"
        ),
        string(&origin),
        string(&record.source),
        string(&record.formulation.display()),
        string(&recipe_digest),
        string(&digest),
        string(&record.calibration.source),
        quantity(record.calibration.scale, "1"),
        quantity(record.calibration.offset_g, "g"),
        quantity(feed.total_g(), "g"),
        normalization(&feed, &groups)?,
        slots.join(","),
        pu_json,
        article_json,
    );
    selection.render(&feed, article, &origin, &recipe_digest, &digest, |point| {
        let point_json = point
            .map(|p| p.render(&groups, achieved.as_ref(), co2.as_ref()))
            .transpose()?
            .unwrap_or_default();
        Ok(format!("{prefix}{point_json}{co2_json}{command_json}}}"))
    })
}
