//! Reduce one authored PROT-TACK-01 withdrawal. See examples/README.md.

#[cfg(test)]
use fchem_durability::RefusalCode;
use fchem_durability::{Result, TackTraceOrigin};
#[path = "support/tack_input.rs"]
mod tack_input;
use tack_input::{invalid, parse};
#[path = "support/json.rs"]
mod json;
use json::quoted;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

const MAX_INPUT_BYTES: u64 = 1024 * 1024;

fn report(document: &str) -> Result<String> {
    if document.len() as u64 > MAX_INPUT_BYTES {
        return Err(invalid("trace document exceeds 1 MiB"));
    }
    let (trace, calibration, location) = parse(document)?;
    let location = location.map_or_else(String::new, |location| {
        format!(
            r#""probe_site":{},"exposure_protocol":{},"#,
            quoted(&location.probe_site),
            quoted(&location.exposure_protocol),
        )
    });
    let (result, support) = if let Some(input) = &calibration {
        let bounded = trace.reduce_with_calibration(input)?;
        let support = format!(
            concat!(
                "{{\"source\":{},\"max_stress_pa\":[\"{}\",\"{}\"],",
                "\"work_j_m2\":[\"{}\",\"{}\"]}}"
            ),
            quoted(&input.source),
            bounded.max_stress_pa.lo(),
            bounded.max_stress_pa.hi(),
            bounded.work_j_m2.lo(),
            bounded.work_j_m2.hi(),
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
            "{}\"extraction\":\"piecewise-linear positive tension per original area\",",
            "\"calibration_support\":{},\"admitted\":false,\"grants\":[],\"trace_document\":{}}}"
        ),
        quoted(origin),
        quoted(&trace.specimen),
        quoted(&trace.checkpoint),
        result.max_stress_pa,
        result.work_j_m2,
        location,
        support,
        quoted(document),
    ))
}

fn run(path: &str) -> Result<String> {
    let input: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(path).map_err(|e| invalid(format!("cannot open trace: {e}")))?)
    };
    let mut document = String::new();
    input
        .take(MAX_INPUT_BYTES + 1)
        .read_to_string(&mut document)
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
        println!(
            "usage: probe_tack FILE|-\nReduce a baseline-corrected PROT-TACK-01 withdrawal to peak stress and work per original area."
        );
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
                quoted(error.code.as_str()),
                quoted(&error.reason),
                quoted(&error.next_actions.join(" ")),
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
        let input = format!(
            "{INPUT}\ncalibration_source=synthetic bounds\nbaseline_offset_n=-1/2,1/2\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001\n"
        );
        let record = report(&input).unwrap();
        assert!(record.contains("\"work_j_m2\":[\"135/8\",\"375/8\"]"));
        assert!(report(&input.replace("force_gain=1,1", "")).is_err());
    }

    #[test]
    fn incomplete_axes_duplicates_and_unfinished_traces_refuse() {
        assert_eq!(
            report(&INPUT.replace("substrate=glass", "# omitted"))
                .unwrap_err()
                .code,
            RefusalCode::MissingAxis,
        );
        assert!(report(&format!("{INPUT}\nprobe_material=steel")).is_err());
        assert!(report(&INPUT.replace("0.005,-1", "0.005,1")).is_err());
        assert!(report(&format!("{INPUT}\nextra_field=1")).is_err());
    }
}
