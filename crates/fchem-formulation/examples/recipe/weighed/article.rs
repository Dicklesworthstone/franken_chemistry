//! Report the final article on the same balance as the feed.
use super::{quantity, string};
use fchem_formulation::basis::weighed::WeighedArticle;

pub(super) fn render(article: &WeighedArticle<'_>, latent: &str) -> String {
    let record = article.record();
    let bounds = article.bounds();
    let retained = bounds.retained_fractions.iter().map(|(name, fraction)| {
        if let Some(declaration) = article.partial_retention().get(name) {
            return format!(
                r#"{{"slot":{},"retention_source":{},"retained_input_fraction":"{}","conditional":true,"retained_mass_projection":{},"outgoing_mass_projection":{},"fraction_projection":{}}}"#,
                string(name), string(&declaration.source), declaration.fraction,
                quantity(bounds.retained_mass_g[name], "g"), quantity(bounds.outgoing_mass_g[name], "g"),
                quantity(*fraction, "1"),
            );
        }
        format!(
            "{{\"slot\":{},\"retention_source\":{},\"fraction_projection\":{}}}",
            string(name), string(&record.retained_slots[name]), quantity(*fraction, "1"),
        )
    }).collect::<Vec<_>>().join(",");
    let loss = if article.partial_retention().is_empty() {
        String::new()
    } else {
        format!(r#","net_loss":{}"#, quantity(bounds.net_loss_g, "g"))
    };
    format!(
        concat!(
            ",\"article\":{{\"basis\":\"whole-finished-article\",\"admitted\":false,",
            "\"method\":\"shared-calibration-loss-and-retention-extrema\",\"residual_gap\":\"0\",",
            "\"source\":{},\"feed_source\":{},\"calibration_source\":{},\"indicated\":{},",
            "\"corrected_mass\":{},\"unassigned_net_loss\":{},\"retained\":[{}],",
            "\"remainder_fraction_projection\":{}{}{}}}"
        ),
        string(&record.source),
        string(&record.feed_source),
        string(&record.calibration_source),
        quantity(record.indicated_g, "g"),
        quantity(bounds.article_mass_g, "g"),
        quantity(bounds.unassigned_loss_g, "g"),
        retained,
        quantity(bounds.remainder_fraction, "1"),
        loss,
        latent,
    )
}
