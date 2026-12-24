//! Read a branch-specific DSC acquisition for the weighed article.
use super::super::{bounds, endpoint, invalid, multiplier, no_extra, slip, take_string, typed};
use crate::basis::pcm_budget::trace::{CoreDscTrace, DscSample, DscTail, HeatFlowSign, MAX_DSC_SAMPLES};
use crate::recipe::toml::Value;
use crate::{FormulationResult, Rational, RationalInterval};

/// The core sample mass. Pans hold milligrams, so a reading below 0.01 mg was most likely written in grams.
fn sample_mass(value: Option<&Value>) -> FormulationResult<RationalInterval> {
    let mass = bounds(value, "sample_mass_mg")?;
    if mass.lo() > Rational::ZERO && mass.lo() < Rational::new(1, 100)? {
        return Err(slip(
            format!("sample_mass_mg {} is below 0.01 mg", typed(value)),
            "Give the core sample mass in milligrams: 0.001 g is 1 mg.",
        ));
    }
    Ok(mass)
}

fn tail(value: Value) -> FormulationResult<DscTail> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("dsc.trace.tail requires a table"));
    };
    let source = take_string(&mut fields, "source")?;
    let support = match take_string(&mut fields, "method")?.as_str() {
        "bounded" => DscTail::Bounded {
            indicated_mj: bounds(fields.remove("indicated_mj").as_ref(), "omitted heat in mJ")?,
            source,
        },
        "first-order-return" => {
            let tau_s = bounds(fields.remove("tau_s").as_ref(), "time constant in seconds")?;
            match fields.remove("terminal_correction_mw") {
                Some(value) => DscTail::FirstOrderReturnWithEndpointError {
                    tau_s, terminal_correction_mw: bounds(Some(&value), "terminal power correction in mW")?, source,
                },
                None => DscTail::FirstOrderReturn { tau_s, source },
            }
        }
        _ => return Err(invalid("DSC tail method must be bounded or first-order-return")),
    };
    no_extra(&fields, "dsc.trace.tail")?;
    Ok(support)
}

pub(super) fn parse(value: Value) -> FormulationResult<CoreDscTrace> {
    let Value::Table(mut fields) = value else {
        return Err(invalid("dsc.trace requires a calorimeter acquisition table"));
    };
    let sign = match take_string(&mut fields, "sign_convention")?.as_str() {
        "endotherm-positive" => HeatFlowSign::EndothermPositive,
        "exotherm-positive" => HeatFlowSign::ExothermPositive,
        _ => return Err(invalid("state the indicated DSC heat-flow sign convention")),
    };
    let sample_mass_mg = sample_mass(fields.remove("sample_mass_mg").as_ref())?;
    let correction_gain = multiplier(fields.remove("correction_gain").as_ref(), "correction_gain")?;
    let window_correction_mj = bounds(fields.remove("window_correction_mj").as_ref(), "window_correction_mj")?;
    let reduction_source = take_string(&mut fields, "reduction_source")?;
    let Some(Value::Array(rows)) = fields.remove("samples") else {
        return Err(invalid("dsc.trace.samples requires rows of [time_s, indicated_mw, baseline_mw]"));
    };
    if !(2..=MAX_DSC_SAMPLES).contains(&rows.len()) {
        return Err(invalid("dsc.trace.samples requires between 2 and 4096 readings"));
    }
    let mut samples = Vec::with_capacity(rows.len());
    for row in rows {
        let Value::Array(row) = row else {
            return Err(invalid("expected one [time_s, indicated_mw, baseline_mw] row"));
        };
        let [time, power, baseline] = row.as_slice() else {
            return Err(invalid("a DSC row requires three quoted exact numbers"));
        };
        samples.push(DscSample {
            time_s: endpoint(time, "time_s")?,
            indicated_mw: endpoint(power, "indicated_mw")?,
            baseline_mw: endpoint(baseline, "baseline_mw")?,
        });
    }
    let tail = fields.remove("tail").map(tail).transpose()?;
    no_extra(&fields, "dsc.trace")?;
    Ok(CoreDscTrace { sign, samples, sample_mass_mg, correction_gain, window_correction_mj, reduction_source, tail })
}
