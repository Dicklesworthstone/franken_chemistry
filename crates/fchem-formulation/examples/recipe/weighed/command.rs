//! Optional balance checks shared by the recipe and both article recharge reports.

use super::{quantity, string};
use fchem_formulation::basis::weighed::{
    Co2LossBound, CommandConflict, CommandVerdict, OffsetLine, ScaleBound, SelectedCo2Balance,
    WeighedFeed,
};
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
    render_verdict(feed, feed.match_command()?)
}

fn render_verdict(feed: &WeighedFeed, verdict: CommandVerdict) -> FormulationResult<String> {
    // A failed check yields a refusal before the CLI or WASM can emit any part of the report.
    if let Err(why) = feed.check_command(&verdict) {
        return Err(FormulationRefusal::new(
            FormulationCode::CompositionEnclosure,
            format!("the command-match verdict failed its separate check: {why}"),
            "Report this as a defect. No command-match verdict is issued for this record.",
        ));
    }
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
    let result = match verdict {
        CommandVerdict::Compatible(found) => {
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
        CommandVerdict::Incompatible(conflict) => format!(
            r#""status":"incompatible","feasible_scale":null,"witness":null,"conflict":{}"#,
            conflict_json(&conflict)
        ),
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

fn line_json(line: &OffsetLine) -> String {
    format!(
        r#"{{"slot":{},"mass_g":{},"reading_g":{}}}"#,
        line.slot
            .as_deref()
            .map_or_else(|| "null".to_owned(), string),
        string(&line.mass_g.to_string()),
        string(&line.reading_g.to_string())
    )
}

fn bound_json(bound: &ScaleBound) -> String {
    match bound {
        ScaleBound::Calibration(scale) => {
            format!(
                r#"{{"source":"calibration","scale":{}}}"#,
                string(&scale.to_string())
            )
        }
        ScaleBound::Pair {
            lower,
            upper,
            scale,
        } => format!(
            r#"{{"source":"pair","scale":{},"lower":{},"upper":{}}}"#,
            string(&scale.to_string()),
            line_json(lower),
            line_json(upper)
        ),
    }
}

/// The certificate behind "incompatible": the record constraints that contradict each other on their own.
fn conflict_json(conflict: &CommandConflict) -> String {
    let slots = conflict
        .slots()
        .into_iter()
        .map(string)
        .collect::<Vec<_>>()
        .join(",");
    match conflict {
        CommandConflict::Parallel { lower, upper } => format!(
            r#"{{"kind":"parallel","slots":[{}],"lower":{},"upper":{}}}"#,
            slots,
            line_json(lower),
            line_json(upper)
        ),
        CommandConflict::Crossing { floor, ceiling } => format!(
            r#"{{"kind":"crossing","slots":[{}],"floor":{},"ceiling":{}}}"#,
            slots,
            bound_json(floor),
            bound_json(ceiling)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fchem_formulation::RecipeDecl;
    use fchem_formulation::recipe::weighed::WeighedBatchInput;

    #[test]
    fn mismatched_verdict_is_refused_before_serialization() {
        let recipe = include_str!("../../../tests/data/recipes/illustrative-2k-pu-a.toml");
        let record = include_str!("../../../tests/data/weighings/illustrative-2k-pu-a.toml");
        let altered = record.replace(r#"water = "0.06""#, r#"water = "0.061""#);
        let declared = RecipeDecl::from_toml(recipe).unwrap();
        let a = WeighedBatchInput::from_toml(&declared, record)
            .unwrap()
            .feed;
        let b = WeighedBatchInput::from_toml(&declared, &altered)
            .unwrap()
            .feed;
        for (feed, other) in [(&a, &b), (&b, &a)] {
            let wrong = other.match_command().unwrap();
            let error = render_verdict(feed, wrong).unwrap_err();
            assert_eq!(error.code.as_str(), "FCHEM-DATA-COMPOSITION-ENCLOSURE");
            assert!(error.reason.contains("command-match verdict failed"));
        }
    }
}
