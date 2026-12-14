//! Optional balance checks shared by the recipe and both article recharge reports.

use super::{quantity, string};
use fchem_formulation::basis::weighed::{Co2LossBound, SelectedCo2Balance, WeighedFeed};
use fchem_formulation::{FormulationCode, FormulationRefusal, FormulationResult};

#[derive(Clone, Copy, Default)]
pub(crate) struct Checks {
    pub command: bool,
    pub co2: bool,
}

impl Checks {
    /// Only consume flags at the current position. Labels are opaque data.
    /// Leave duplicate or unknown arguments for the caller to reject.
    pub(crate) fn take(args: &mut &[String]) -> Self {
        let mut checks = Self::default();
        while let [flag, rest @ ..] = *args {
            match flag.as_str() {
                "--check-command" if !checks.command => checks.command = true,
                "--check-co2" if !checks.co2 => checks.co2 = true,
                _ => break,
            }
            *args = rest;
        }
        checks
    }
}

pub(super) fn missing_co2_inputs() -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::CompositionEnclosure,
        "the water-derived CO2 loss check needs PU chemistry and a whole-article weighing",
        "Supply [pu] with residual water and inactive slots, and [article] for this batch.",
    )
}

pub(super) fn co2(row: Co2LossBound) -> String {
    render_co2(row, "")
}

pub(super) fn selected_co2(balance: SelectedCo2Balance) -> String {
    let fraction = balance
        .retained_fraction_if_only_co2
        .map_or_else(|| "null".to_owned(), |range| quantity(range, "1"));
    let scenario = format!(
        concat!(
            r#","if_limiting_reagent_exhausted":{{"assumes_no_added_mass":true,"#,
            r#""water_extent":{},"generated_co2":{},"minimum_retained_co2_g":"{}","#,
            r#""retained_fraction_if_only_co2":{}}}"#
        ),
        quantity(balance.water_extent_mol, "mol"),
        quantity(balance.generated_co2_g, "g"),
        balance.minimum_retained_co2_g,
        fraction,
    );
    render_co2(balance.loss, &scenario)
}

fn render_co2(row: Co2LossBound, scenario: &str) -> String {
    let status = if row.excess_loss_lower_g.is_zero() {
        "inconclusive"
    } else {
        "water-co2-alone-insufficient"
    };
    format!(
        concat!(
            r#"{{"model_status":"Estimated","admitted":false,"used_in_prediction":false,"#,
            r#""assumption":"PU-CONV-1, two NCO per water, water first, unrestricted escape","#,
            r#""status":"{}","excess_loss_lower_g":"{}","net_loss_g":"{}","co2_ceiling_g":"{}","#,
            r#""max_water_extent_mol":"{}","scale":"{}","offset_g":"{}","water_g":"{}","#,
            r#""residual_water_upper_g":"{}","isocyanate_g":"{}"{}}}"#
        ),
        status,
        row.excess_loss_lower_g,
        row.net_loss_g,
        row.co2_ceiling_g,
        row.max_water_extent_mol,
        row.scale,
        row.offset_g,
        row.water_g,
        row.residual_water_g,
        row.isocyanate_g,
        scenario,
    )
}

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
