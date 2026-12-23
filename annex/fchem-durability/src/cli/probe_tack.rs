//! Reduce one PROT-TACK-01 withdrawal document. See examples/README.md.

use std::process::ExitCode;

use super::migrant_film::CliOutcome;
use super::{outcome, read_text, string};
use crate::Result;
use crate::tack_documents::{MAX_DOCUMENT_BYTES, Withdrawal, invalid};

fn report(document: &str) -> Result<String> {
    let Withdrawal {
        trace,
        calibration,
        location,
    } = Withdrawal::parse(document)?;
    let location = location.map_or_else(String::new, |location| {
        format!(
            r#""probe_site":{},"exposure_protocol":{},"#,
            string(&location.probe_site),
            string(&location.exposure_protocol),
        )
    });
    let (result, support) = if let Some(input) = &calibration {
        let bounded = trace.reduce_with_calibration(input)?;
        let support = format!(
            concat!(
                "{{\"source\":{},\"max_stress_pa\":[\"{}\",\"{}\"],",
                "\"work_j_m2\":[\"{}\",\"{}\"]}}"
            ),
            string(&input.source),
            bounded.max_stress_pa.lo(),
            bounded.max_stress_pa.hi(),
            bounded.work_j_m2.lo(),
            bounded.work_j_m2.hi(),
        );
        (bounded.nominal, support)
    } else {
        (trace.reduce()?, String::from("null"))
    };
    let work = result.work_j_m2;
    let work = if work.lo() == work.hi() {
        string(&work.lo().to_string())
    } else {
        format!(
            "[{},{}]",
            string(&work.lo().to_string()),
            string(&work.hi().to_string())
        )
    };
    Ok(format!(
        concat!(
            "{{\"protocol\":\"PROT-TACK-01\",\"origin\":{},\"specimen\":{},\"checkpoint\":{},",
            "\"probe_tack_max_stress_pa\":\"{}\",\"probe_tack_work_j_m2\":{},",
            "{}\"extraction\":\"piecewise-linear positive tension per original area\",",
            "\"calibration_support\":{},\"admitted\":false,\"grants\":[],\"trace_document\":{}}}"
        ),
        string(trace.origin.name()),
        string(&trace.specimen),
        string(&trace.checkpoint),
        result.max_stress_pa,
        work,
        location,
        support,
        string(document),
    ))
}

/// Reduce a document that the caller has read.
#[must_use]
pub fn execute_document(document: &str) -> CliOutcome {
    outcome(report(document))
}

/// Run this command on the arguments of the process and print its record.
#[must_use]
pub fn main() -> ExitCode {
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
    let done = outcome(
        read_text(path, MAX_DOCUMENT_BYTES, ["trace", "UTF-8 trace"], invalid)
            .and_then(|text| report(&text)),
    );
    println!("{}", done.output);
    ExitCode::from(done.exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RefusalCode;

    const INPUT: &str = include_str!("../../examples/inputs/withdrawal.tack");

    #[test]
    fn control_reports_exact_sampled_endpoints_and_original_origin() {
        let record = report(INPUT).unwrap();
        assert!(record.contains("\"probe_tack_max_stress_pa\":\"20000\""));
        assert!(record.contains("\"probe_tack_work_j_m2\":\"30\""));
        assert!(record.contains("\"origin\":\"synthetic-control\""));
        assert!(record.contains(&string(INPUT)));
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
