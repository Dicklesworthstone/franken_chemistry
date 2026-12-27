//! The fchem.pcm-cycling.v1 document. Settings shared across all acquisitions
//! occur once, even if the instrument repeats them on every exported row.

use super::{Acquisition, GainMode, I, Program, R, Result, ScanError, at, refuse};
use fchem_formulation::basis::pcm_budget::trace::{
    CoreDscTrace, DscSample, DscTail, HeatFlowSign, MAX_DSC_SAMPLES,
};
use fchem_formulation::recipe::toml::{self, Value};
use std::collections::BTreeMap;

type Table = BTreeMap<String, Value>;
const EXAMPLE: &str = "Use the fields and units in docs/examples/pcm-retention.toml.";
const MISSING: &str = "FCHEM-ID-MISSING-AXIS";
const BASELINE: &str = "FCHEM-PROT-BASELINE-UNSTATED";
const MASS: &str = "FCHEM-PROT-MASS-MISSING";

fn invalid(reason: impl Into<String>) -> ScanError {
    refuse("FCHEM-IO-SCHEMA-INVALID", reason, EXAMPLE)
}

fn required(t: &mut Table, name: &str) -> Result<Value> {
    t.remove(name).ok_or_else(|| {
        let (code, action) = match name {
            "baseline_method" => (BASELINE, "Name the baseline method behind the baseline mW column."),
            "original_mass_mg" => (MASS, "Supply the original net mass of the composite coupon in mg."),
            "tail" => ("FCHEM-PROT-TAIL-UNBOUNDED", "Bound the heat outside the window or give the supported time constant of the return to baseline."),
            _ => (MISSING, EXAMPLE),
        };
        refuse(code, format!("missing {name}"), action)
    })
}

fn finish(t: Table) -> Result<()> {
    if let Some(key) = t.keys().next() {
        return Err(invalid(format!("unexpected field {key:?}")));
    }
    Ok(())
}

fn table(t: &mut Table, key: &str) -> Result<Table> {
    match required(t, key)? {
        Value::Table(data) => Ok(data),
        _ => Err(invalid(format!("{key} must be a table"))),
    }
}

fn label(t: &mut Table, key: &str) -> Result<String> {
    if let Value::Str(s) = required(t, key)?
        && !s.trim().is_empty()
        && s.len() <= 1024
        && !s.chars().any(char::is_control)
    {
        return Ok(s);
    }
    Err(refuse(
        if key == "baseline_method" {
            BASELINE
        } else {
            MISSING
        },
        format!("{key} needs 1–1024 bytes of nonblank text without control characters"),
        EXAMPLE,
    ))
}

fn exact(v: &Value, name: &str) -> Result<R> {
    if let Value::Str(s) = v {
        return s.parse::<R>().map_err(|e| {
            let mut problem = ScanError::from(e);
            problem.reason = format!("invalid {name} = {s:?}: {}", problem.reason);
            problem
        });
    }
    Err(invalid(format!("quote each exact number in {name}")))
}

fn bounds(t: &mut Table, key: &str) -> Result<I> {
    if let Value::Array(xs) = required(t, key)?
        && let [low, high] = xs.as_slice()
    {
        let (a, b) = (exact(low, key)?, exact(high, key)?);
        if a <= b {
            return Ok(I::new(a, b)?);
        }
    }
    Err(invalid(format!(
        "{key} needs [lower, upper] in increasing order, equal endpoints allowed"
    )))
}

fn mass(t: &mut Table, key: &str) -> Result<I> {
    let v = bounds(t, key)?;
    if v.lo() <= R::ZERO {
        return Err(refuse(
            MASS,
            format!("{key} must be strictly positive"),
            "Weigh the net composite mass after subtracting the pan.",
        ));
    }
    if v.lo() < R::new(1, 100)? {
        return Err(invalid(format!(
            "{key} starts below 0.01 mg. Check the mass units. 0.001 g is 1 mg."
        )));
    }
    Ok(v)
}

fn settings(t: &mut Table) -> Result<Program> {
    if label(t, "schema")? != "fchem.pcm-cycling.v1" {
        return Err(invalid("expected fchem.pcm-cycling.v1"));
    }
    if label(t, "sample")? != "whole-composite" || label(t, "mass_basis")? != "original" {
        return Err(refuse(
            MISSING,
            "retention requires the whole-composite sample on its original mass basis",
            "Use the same complete coupon at every cycle, with mass_basis = \"original\". Never substitute a per-core or per-surviving-gram heat.",
        ));
    }
    let origin = label(t, "origin")?;
    if !matches!(origin.as_str(), "synthetic" | "instrument") {
        return Err(invalid(
            "use synthetic controls or instrument data from one coupon, separately",
        ));
    }
    let cycle_kind = label(t, "cycle_kind")?;
    if !matches!(cycle_kind.as_str(), "thermal" | "mechanical") {
        return Err(refuse(
            MISSING,
            "cycle_kind must be thermal or mechanical",
            "Use one declared cycling program per file.",
        ));
    }
    let gain_mode = match label(t, "gain_mode")?.as_str() {
        "shared" => GainMode::Shared,
        "per_scan" => GainMode::PerScan,
        _ => return Err(invalid("gain_mode must be shared or per_scan")),
    };
    let window_k = bounds(t, "window_k")?;
    let scan_rate_k_min = exact(&required(t, "scan_rate_k_min")?, "scan_rate_k_min")?;
    if window_k.lo() <= R::ZERO || window_k.lo() == window_k.hi() || scan_rate_k_min <= R::ZERO {
        return Err(invalid(
            "supply a positive scan rate in K/min and a strictly increasing, positive window in K",
        ));
    }
    Ok(Program {
        origin,
        specimen: label(t, "specimen")?,
        capsule_state: label(t, "capsule_state")?,
        cycle_kind,
        cycle_descriptor: label(t, "cycle_descriptor")?,
        original_mass_mg: mass(t, "original_mass_mg")?,
        mass_source: label(t, "mass_source")?,
        baseline_method: label(t, "baseline_method")?,
        window_k,
        scan_rate_k_min,
        gain_mode,
    })
}

fn tail(mut t: Table) -> Result<DscTail> {
    let source = label(&mut t, "source")?;
    let result = match label(&mut t, "method")?.as_str() {
        "bounded" => DscTail::Bounded {
            indicated_mj: bounds(&mut t, "indicated_mj")?,
            source,
        },
        "first-order-return" => {
            let tau_s = bounds(&mut t, "tau_s")?;
            if t.contains_key("terminal_correction_mw") {
                DscTail::FirstOrderReturnWithEndpointError {
                    tau_s,
                    terminal_correction_mw: bounds(&mut t, "terminal_correction_mw")?,
                    source,
                }
            } else {
                DscTail::FirstOrderReturn { tau_s, source }
            }
        }
        _ => {
            return Err(invalid(
                "use bounded or first-order-return for the tail method",
            ));
        }
    };
    finish(t)?;
    Ok(result)
}

fn samples(t: &mut Table, duration: R) -> Result<Vec<DscSample>> {
    let shape = "give 2 to 4096 samples as [elapsed_s, indicated_mw, baseline_mw]";
    let Value::Array(rows) = required(t, "samples")? else {
        return Err(invalid(shape));
    };
    if !(2..=MAX_DSC_SAMPLES).contains(&rows.len()) {
        return Err(invalid(shape));
    }
    let mut samples = Vec::with_capacity(rows.len());
    for (i, row) in rows.into_iter().enumerate() {
        let Value::Array(row) = row else {
            return Err(invalid(shape));
        };
        let [time, power, baseline] = row.as_slice() else {
            return Err(invalid(format!("row {}: {shape}", i + 1)));
        };
        samples.push(DscSample {
            time_s: exact(time, "elapsed_s")?,
            indicated_mw: exact(power, "indicated_mw")?,
            baseline_mw: exact(baseline, "baseline_mw")?,
        });
    }
    if samples.first().map(|s| s.time_s) != Some(R::ZERO)
        || samples.last().map(|s| s.time_s) != Some(duration)
    {
        return Err(refuse(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!("the window and heating rate require samples from 0 to {duration} seconds"),
            "Check elapsed time in seconds against the same integration window in K and scan rate in K/min.",
        ));
    }
    Ok(samples)
}

fn acquisition(n: u32, value: Value, initial: I, duration: R) -> Result<Acquisition> {
    let Value::Table(mut t) = value else {
        return Err(invalid("each scan must be a table"));
    };
    if label(&mut t, "event")? != "isolated-melt" {
        return Err(refuse(
            "FCHEM-PROT-OVERLAP",
            "a single isolated melting event is required",
            "Supply an isolated full melting branch. Overlapping events require a separate deconvolution model.",
        ));
    }
    let sign = match label(&mut t, "sign_convention")?.as_str() {
        "endotherm-positive" => HeatFlowSign::EndothermPositive,
        "exotherm-positive" => HeatFlowSign::ExothermPositive,
        _ => {
            return Err(invalid(
                "specify endotherm-positive or exotherm-positive for sign_convention",
            ));
        }
    };
    let remaining_mass_mg = if t.contains_key("remaining_mass_mg") {
        if n == 0 {
            return Err(invalid("use original_mass_mg alone at cycle zero"));
        }
        Some(mass(&mut t, "remaining_mass_mg")?)
    } else {
        None
    };
    let scan = Acquisition {
        cycle_index: n,
        scan_id: label(&mut t, "scan_id")?,
        history: label(&mut t, "history")?,
        remaining_mass_mg,
        gain_source: label(&mut t, "gain_source")?,
        trace: CoreDscTrace {
            sign,
            samples: samples(&mut t, duration)?,
            sample_mass_mg: initial,
            correction_gain: bounds(&mut t, "correction_gain")?,
            window_correction_mj: bounds(&mut t, "window_correction_mj")?,
            reduction_source: label(&mut t, "reduction_source")?,
            tail: Some(tail(table(&mut t, "tail")?)?),
        },
    };
    finish(t)?;
    Ok(scan)
}

pub(super) fn parse(text: &str) -> Result<(Program, Vec<Acquisition>)> {
    let mut t = toml::parse(text)
        .map_err(|e| invalid(e.reason.replacen("recipe file", "cycling file", 1)))?;
    if t.contains_key("field_time") || t.contains_key("service_life") {
        return Err(refuse(
            "FCHEM-DUR-SERVICE-LIFE",
            "cycle counts give no service-life equivalence",
            "Report the observed cycle indices. A field prediction requires a separately validated transfer law.",
        ));
    }
    let program = settings(&mut t)?;
    let data = table(&mut t, "scans")?;
    finish(t)?;
    if !(2..=64).contains(&data.len()) || !data.contains_key("0") {
        return Err(refuse(
            MISSING,
            "supply a reference at cycle zero and 1 to 63 later scans",
            EXAMPLE,
        ));
    }
    let duration = program
        .window_k
        .hi()
        .checked_sub(program.window_k.lo())?
        .checked_mul(R::integer(60))?
        .checked_div(program.scan_rate_k_min)?;
    let mut scans = Vec::with_capacity(data.len());
    for (name, row) in data {
        let n = name
            .parse::<u32>()
            .ok()
            .filter(|n| n.to_string() == name)
            .ok_or_else(|| {
                invalid(format!(
                    "invalid cycle index {name:?}, use a nonnegative integer without leading zeros"
                ))
            })?;
        scans.push(acquisition(n, row, program.original_mass_mg, duration).map_err(|e| at(n, e))?);
    }
    scans.sort_unstable_by_key(|s| s.cycle_index);
    Ok((program, scans))
}
