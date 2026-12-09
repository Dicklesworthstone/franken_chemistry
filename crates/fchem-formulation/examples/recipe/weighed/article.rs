//! Report the final article on the same balance as the feed.
use fchem_formulation::basis::weighed::WeighedArticle;
use super::{quantity, string};

pub(super) fn render(article: &WeighedArticle<'_>, latent: &str) -> String {
    let record = article.record();
    let bounds = article.bounds();
    let retained = bounds.retained_fractions.iter().map(|(name, fraction)| {
        format!(
            "{{\"slot\":{},\"retention_source\":{},\"fraction_projection\":{}}}",
            string(name), string(&record.retained_slots[name]), quantity(*fraction, "1"),
        )
    }).collect::<Vec<_>>().join(",");
    format!(
        concat!(
            ",\"article\":{{\"basis\":\"whole-finished-article\",\"admitted\":false,",
            "\"method\":\"shared-calibration-loss-and-retention-extrema\",\"residual_gap\":\"0\",",
            "\"source\":{},\"feed_source\":{},\"calibration_source\":{},\"indicated\":{},",
            "\"corrected_mass\":{},\"unassigned_net_loss\":{},\"retained\":[{}],",
            "\"remainder_fraction_projection\":{}{}}}"
        ),
        string(&record.source), string(&record.feed_source), string(&record.calibration_source),
        quantity(record.indicated_g, "g"), quantity(bounds.article_mass_g, "g"),
        quantity(bounds.net_loss_g, "g"), retained, quantity(bounds.remainder_fraction, "1"), latent,
    )
}
