//! Reduce one authored PROT-TACK-01 withdrawal. See examples/README.md.

use fchem_durability::{
    MAX_TACK_SAMPLES, ProbeTackMethod, ProbeTackTrace, Rational, Refusal, RefusalCode, Result,
    TackCalibration, TackTraceOrigin, WithdrawalSample,
};
use fchem_elements::RationalInterval;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

const MAX_INPUT_BYTES: u64 = 1024 * 1024;

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::ExtractUndefined,
        reason,
        "Use the documented probe_tack key=value format and sample=separation_m,force_n rows.",
    )
}

fn take<'a>(fields: &mut BTreeMap<&str, &'a str>, name: &str) -> Result<&'a str> {
    fields.remove(name).ok_or_else(|| {
        Refusal::new(
            RefusalCode::MissingAxis,
            format!("missing {name}"),
            format!("Supply the required {name} field."),
        )
    })
}

fn number(value: &str, field: &str) -> Result<Rational> {
    value.parse().map_err(|error: Refusal| {
        if error.code == RefusalCode::Overflow {
            error
        } else {
            invalid(format!("{field} requires a finite decimal, integer or fraction"))
        }
    })
}

fn interval(value: &str, field: &str) -> Result<RationalInterval> {
    let (lo, hi) = value.split_once(',').ok_or_else(|| invalid(format!("{field} needs low,high bounds")))?;
    let (lo, hi) = (number(lo.trim(), field)?, number(hi.trim(), field)?);
    if lo > hi {
        return Err(invalid(format!("{field} bounds are reversed")));
    }
    RationalInterval::new(lo, hi)
}

fn parse(document: &str) -> Result<(ProbeTackTrace, Option<TackCalibration>)> {
    let mut fields = BTreeMap::new();
    let mut samples = Vec::new();
    for (index, line) in document.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| invalid(format!("expected key=value at line {}", index + 1)))?;
        let (name, value) = (name.trim(), value.trim());
        if name == "sample" {
            if samples.len() == MAX_TACK_SAMPLES {
                return Err(invalid("too many withdrawal samples"));
            }
            let (x, y) = value.split_once(',').ok_or_else(|| invalid("sample needs two columns"))?;
            samples.push(WithdrawalSample {
                separation_m: number(x.trim(), "separation_m")?,
                tensile_force_n: number(y.trim(), "tensile_force_n")?,
            });
        } else if fields.insert(name, value).is_some() {
            return Err(invalid(format!("duplicate field {name}")));
        }
    }
    let origin = match take(&mut fields, "origin")? {
        "declared-measurement" => TackTraceOrigin::DeclaredMeasurement,
        "synthetic-control" => TackTraceOrigin::SyntheticControl,
        _ => return Err(invalid("origin must be declared-measurement or synthetic-control")),
    };
    let method = ProbeTackMethod {
        probe_material: take(&mut fields, "probe_material")?.into(),
        probe_geometry: take(&mut fields, "probe_geometry")?.into(),
        probe_surface_finish: take(&mut fields, "probe_surface_finish")?.into(),
        contact_time_s: number(take(&mut fields, "contact_time_s")?, "contact_time_s")?,
        contact_pressure_pa: number(take(&mut fields, "contact_pressure_pa")?, "contact_pressure_pa")?,
        debond_rate_m_s: number(take(&mut fields, "debond_rate_m_s")?, "debond_rate_m_s")?,
        temperature_k: number(take(&mut fields, "temperature_k")?, "temperature_k")?,
        relative_humidity: number(take(&mut fields, "relative_humidity")?, "relative_humidity")?,
        film_thickness_m: number(take(&mut fields, "film_thickness_m")?, "film_thickness_m")?,
        substrate: take(&mut fields, "substrate")?.into(),
        contamination: take(&mut fields, "contamination")?.into(),
    };
    let trace = ProbeTackTrace {
        method,
        origin,
        specimen: take(&mut fields, "specimen")?.into(),
        checkpoint: take(&mut fields, "checkpoint")?.into(),
        trace_source: take(&mut fields, "trace_source")?.into(),
        baseline_source: take(&mut fields, "baseline_source")?.into(),
        original_area_m2: number(take(&mut fields, "original_area_m2")?, "original_area_m2")?,
        area_source: take(&mut fields, "area_source")?.into(),
        failure_mode: take(&mut fields, "failure_mode")?.into(),
        residue: take(&mut fields, "residue")?.into(),
        samples,
    };
    let calibration = if let Some(source) = fields.remove("calibration_source") {
        Some(TackCalibration {
            source: source.into(),
            baseline_offset_n: interval(take(&mut fields, "baseline_offset_n")?, "baseline_offset_n")?,
            force_gain: interval(take(&mut fields, "force_gain")?, "force_gain")?,
            separation_gain: interval(take(&mut fields, "separation_gain")?, "separation_gain")?,
            original_area_m2: interval(take(&mut fields, "area_support_m2")?, "area_support_m2")?,
        })
    } else {
        None
    };
    if let Some(name) = fields.keys().next() {
        return Err(invalid(format!("unknown field {name}")));
    }
    Ok((trace, calibration))
}

fn quoted(text: &str) -> String {
    let mut result = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c < ' ' => write!(result, "\\u{:04x}", c as u32).expect("String write"),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}

fn report(document: &str) -> Result<String> {
    if document.len() as u64 > MAX_INPUT_BYTES {
        return Err(invalid("trace document exceeds 1 MiB"));
    }
    let (trace, calibration) = parse(document)?;
    let (result, support) = if let Some(input) = &calibration {
        let bounded = trace.reduce_with_calibration(input)?;
        let support = format!(
            concat!(
                "{{\"source\":{},\"max_stress_pa\":[\"{}\",\"{}\"],",
                "\"work_j_m2\":[\"{}\",\"{}\"]}}"
            ),
            quoted(&input.source), bounded.max_stress_pa.lo(), bounded.max_stress_pa.hi(),
            bounded.work_j_m2.lo(), bounded.work_j_m2.hi(),
        );
        (bounded.nominal, support)
    } else {
        (trace.reduce()?, String::from("null"))
    };
    let origin = match trace.origin {
        TackTraceOrigin::DeclaredMeasurement => "declared-measurement",
        TackTraceOrigin::SyntheticControl => "synthetic-control",
    };
    Ok(format!(
        concat!(
            "{{\"protocol\":\"PROT-TACK-01\",\"origin\":{},\"specimen\":{},\"checkpoint\":{},",
            "\"probe_tack_max_stress_pa\":\"{}\",\"probe_tack_work_j_m2\":\"{}\",",
            "\"extraction\":\"piecewise-linear positive tension per original area\",",
            "\"calibration_support\":{},\"admitted\":false,\"grants\":[],\"trace_document\":{}}}"
        ),
        quoted(origin), quoted(&trace.specimen), quoted(&trace.checkpoint),
        result.max_stress_pa, result.work_j_m2, support, quoted(document),
    ))
}

fn run(path: &str) -> Result<String> {
    let input: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(path).map_err(|e| invalid(format!("cannot open trace: {e}")))?)
    };
    let mut document = String::new();
    input.take(MAX_INPUT_BYTES + 1).read_to_string(&mut document)
        .map_err(|e| invalid(format!("cannot read UTF-8 trace: {e}")))?;
    report(&document)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: probe_tack FILE|-");
        return ExitCode::from(2);
    };
    if path == "--help" || path == "-h" {
        println!("usage: probe_tack FILE|-\nReduce a baseline-corrected PROT-TACK-01 withdrawal to peak stress and work per original area.");
        return ExitCode::SUCCESS;
    }
    match run(path) {
        Ok(record) => {
            println!("{record}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!(
                "{{\"refusal\":{},\"reason\":{},\"repair\":{}}}",
                quoted(error.code.as_str()), quoted(&error.reason), quoted(&error.next_actions.join(" ")),
            );
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("inputs/withdrawal.tack");

    #[test]
    fn control_reports_exact_sampled_endpoints_and_original_origin() {
        let record = report(INPUT).unwrap();
        assert!(record.contains("\"probe_tack_max_stress_pa\":\"20000\""));
        assert!(record.contains("\"probe_tack_work_j_m2\":\"30\""));
        assert!(record.contains("\"origin\":\"synthetic-control\""));
        assert!(record.contains(&quoted(INPUT)));
    }

    #[test]
    fn optional_calibration_is_complete_or_refused() {
        let input = format!("{INPUT}\ncalibration_source=synthetic bounds\nbaseline_offset_n=-1/2,1/2\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001\n");
        let record = report(&input).unwrap();
        assert!(record.contains("\"work_j_m2\":[\"135/8\",\"375/8\"]"));
        assert!(report(&input.replace("force_gain=1,1", "")).is_err());
    }

    #[test]
    fn incomplete_axes_duplicates_and_unfinished_traces_refuse() {
        assert_eq!(
            report(&INPUT.replace("substrate=glass", "# omitted")).unwrap_err().code,
            RefusalCode::MissingAxis,
        );
        assert!(report(&format!("{INPUT}\nprobe_material=steel")).is_err());
        assert!(report(&INPUT.replace("0.005,-1", "0.005,1")).is_err());
        assert!(report(&format!("{INPUT}\nextra_field=1")).is_err());
    }
}
