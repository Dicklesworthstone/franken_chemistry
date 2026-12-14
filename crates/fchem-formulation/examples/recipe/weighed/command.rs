//! Optional feed-only check shared by the recipe and both article recharge reports.

use super::{quantity, string};
use fchem_formulation::FormulationResult;
use fchem_formulation::basis::weighed::WeighedFeed;

pub(super) fn render(feed: &WeighedFeed) -> FormulationResult<String> {
    let mut projections = Vec::new();
    let mut all_individual = true;
    for mass in feed.masses() {
        let bounds = mass.corrected_g()?;
        let contains = bounds.contains(mass.programmed_g);
        all_individual &= contains;
        projections.push(format!(
            r#"{{"slot":{},"corrected":{},"contains_programmed":{}}}"#,
            string(mass.slot),
            quantity(bounds, "g"),
            contains
        ));
    }
    let result = match feed.match_command()? {
        Some(found) => {
            let readings = found
                .readings_g
                .iter()
                .map(|(slot, &value)| format!("{}:{}", string(slot), string(&value.to_string())))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                concat!(
                    r#""status":"compatible","feasible_scale":{},"#,
                    r#""witness":{{"scale":{},"offset_g":{},"indicated_g":{{{}}}}}"#
                ),
                quantity(found.feasible_scale, "1"),
                string(&found.feasible_scale.lo().to_string()),
                string(&found.offset_g.to_string()),
                readings
            )
        }
        None => r#""status":"incompatible","feasible_scale":null,"witness":null"#.to_owned(),
    };
    Ok(format!(
        concat!(
            r#","command_match":{{"scope":"exact programmed feed masses under one shared calibration","#,
            r#""all_slots_individually_compatible":{},"projections":[{}],{}}}"#
        ),
        all_individual,
        projections.join(","),
        result
    ))
}
