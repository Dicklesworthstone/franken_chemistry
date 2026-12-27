//! Evaluate a finite inspection roster from its schedule and its withdrawal documents. See examples/README.md.

use super::migrant_film::CliOutcome;
use super::{outcome, read_text, string};
use crate::Result;
use crate::crossing::path_refusal;
use crate::tack_documents::MAX_DOCUMENT_BYTES;
use crate::tack_documents::panel::{PanelAnswer, PanelDocuments};
use crate::tack_panel::MAX_PANEL_VISITS;

fn report(schedule: &str, withdrawals: &[String]) -> Result<String> {
    let mut documents = PanelDocuments::new(schedule)?;
    for document in withdrawals {
        documents.add(document)?;
    }
    Ok(render(&documents.evaluate()?, schedule, withdrawals))
}

fn render(answer: &PanelAnswer, schedule: &str, withdrawals: &[String]) -> String {
    let rows = answer
        .result
        .specimens
        .iter()
        .map(|row| {
            let visits = row
                .supports
                .iter()
                .zip(&answer.checkpoints)
                .map(|(support, (label, time_s))| {
                    let bounds = support.map_or_else(
                        || String::from("null"),
                        |s| format!(r#"{{"lo":"{}","hi":"{}"}}"#, s.lo(), s.hi()),
                    );
                    format!(
                        r#"{{"checkpoint":{},"time_s":"{}","support":{}}}"#,
                        string(label),
                        time_s,
                        bounds
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{{"specimen":{},"certain":{},"possible":{},"inspections":[{}]}}"#,
                string(&row.specimen),
                row.certain,
                row.possible,
                visits
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let documents = withdrawals
        .iter()
        .map(|document| string(document))
        .collect::<Vec<_>>()
        .join(",");
    let rounding = if answer.result.work_rounded {
        format!(
            r#""work_rounded":true,"work_rounding":{},"#,
            string(crate::WORK_ROUNDED_NOTE)
        )
    } else {
        String::new()
    };
    format!(
        concat!(
            r#"{{"protocol":"PROT-TACK-01","estimand":"instrumental tack in inspected panel","origin":{},"#,
            r#""endpoint":{},"failure_if":"strictly-above","threshold":"{}","unit":{},"event":{},"horizon_s":"{}","#,
            r#""specimen_count":{},"certain_count":{},"possible_count":{},"panel_fraction":{{"lo":"{}","hi":"{}"}},"#,
            r#""specimens":[{}],{}"admitted":false,"grants":[],"panel_document":{},"withdrawal_documents":[{}]}}"#
        ),
        string(answer.origin.name()),
        string(answer.endpoint.name()),
        answer.threshold,
        string(answer.endpoint.unit()),
        string(answer.event.name()),
        answer.horizon_s,
        answer.result.specimens.len(),
        answer.result.certain_count,
        answer.result.possible_count,
        answer.result.fraction.lo(),
        answer.result.fraction.hi(),
        rows,
        rounding,
        string(schedule),
        documents,
    )
}

/// Evaluate documents that the caller has read. The order of the withdrawals changes nothing but their order in the record.
#[must_use]
pub fn execute_documents(schedule: &str, withdrawals: &[String]) -> CliOutcome {
    outcome(report(schedule, withdrawals))
}

fn read(path: &str, limit: usize) -> Result<String> {
    read_text(
        path,
        limit,
        ["panel input"; 2],
        "panel exceeds per-document or total input byte limit",
        path_refusal,
    )
}

/// `PANEL TRACE...`, of which at most one is `-`. Each document is read and checked before the next one is opened.
pub(super) fn run(paths: &[String]) -> Result<String> {
    if !(2..=MAX_PANEL_VISITS + 1).contains(&paths.len())
        || paths.iter().filter(|p| p.as_str() == "-").count() > 1
    {
        return Err(path_refusal(
            "supply a panel file followed by its withdrawal files; at most one may use stdin",
        ));
    }
    let schedule = read(&paths[0], MAX_DOCUMENT_BYTES)?;
    let mut documents = PanelDocuments::new(schedule.as_str())?;
    let mut withdrawals = Vec::new();
    for path in &paths[1..] {
        let document = read(path, documents.next_limit())?;
        documents.add(&document)?;
        withdrawals.push(document);
    }
    Ok(render(&documents.evaluate()?, &schedule, &withdrawals))
}

#[cfg(test)]
mod tests {
    use super::*;
    const MANIFEST: &str = include_str!("../../examples/inputs/tack-panel/panel.exposure");
    const A_WET: &str = include_str!("../../examples/inputs/tack-panel/a-wet.tack");
    const A_DRY: &str = include_str!("../../examples/inputs/tack-panel/a-dry.tack");
    const B_WET: &str = include_str!("../../examples/inputs/tack-panel/b-wet.tack");

    fn inputs() -> Vec<String> {
        [A_WET, A_DRY, B_WET].map(str::to_owned).to_vec()
    }

    fn inspect(schedule: &str, documents: &[String]) -> Result<String> {
        report(schedule, documents)
    }

    /// Whether a panel takes the document at all.
    fn withdrawal(document: String) -> Result<()> {
        PanelDocuments::new(MANIFEST)?.add(&document)
    }

    #[test]
    fn linked_withdrawals_produce_replayable_panel_bounds_for_three_events() {
        let docs = inputs();
        let first = inspect(MANIFEST, &docs).unwrap();
        assert!(first.contains(r#""certain_count":1,"possible_count":2"#));
        assert!(first.contains(r#""panel_fraction":{"lo":"1/2","hi":"1"}"#));
        assert!(first.contains(&string(B_WET)));
        assert!(first.contains(r#""time_s":"20","support":null"#));
        for query in ["event=terminal", "event=persistent\ndwell_s=10"] {
            let result = inspect(&MANIFEST.replace("event=first", query), &docs).unwrap();
            assert!(result.contains(r#""certain_count":0,"possible_count":1"#));
        }
    }

    #[test]
    fn measured_acquisitions_must_independently_match_the_planned_site_and_exposure() {
        let manifest = MANIFEST.replace("origin=synthetic-control", "origin=declared-measurement");
        let declared =
            |text: &str| text.replace("origin=synthetic-control", "origin=declared-measurement");
        let mut docs = vec![declared(A_WET), declared(A_DRY), declared(B_WET)];
        assert!(inspect(&manifest, &docs).is_ok());

        // Renaming the second site in the schedule cannot repair a reused physical site.
        docs[1] = declared(&A_DRY.replace("probe_site=right", "probe_site=left"));
        assert!(inspect(&manifest, &docs).is_err());
        docs[1] = declared(&A_DRY.replace(
            "exposure_protocol=synthetic wet exposure followed by drying",
            "exposure_protocol=another humidity program",
        ));
        assert!(inspect(&manifest, &docs).is_err());
        let unlabeled = A_DRY
            .lines()
            .filter(|l| !l.starts_with("probe_site=") && !l.starts_with("exposure_protocol="))
            .collect::<Vec<_>>()
            .join("\n");
        docs[1] = declared(&unlabeled);
        assert!(inspect(&manifest, &docs).is_err());
        assert!(withdrawal(A_DRY.replace("probe_site=right\n", "")).is_err());
    }

    #[test]
    fn malformed_bindings_unrepresented_units_and_missing_calibrations_refuse() {
        let docs = inputs();
        for manifest in [
            MANIFEST.replace("missing=B|dry|post-drying acquisition unavailable", ""),
            MANIFEST.replace("B/wet", "A/wet"),
            MANIFEST.replace("A|dry|right", "A|dry|left"),
            MANIFEST.replace("unit=J/m2", "unit=Pa"),
            MANIFEST.replace("specimen=B", "specimen=C"),
        ] {
            assert!(inspect(&manifest, &docs).is_err());
        }
        assert!(inspect(MANIFEST, &docs[..2]).is_err());
        let uncalibrated = A_WET.split("calibration_source=").next().unwrap();
        assert!(withdrawal(uncalibrated.to_owned()).is_err());
    }

    #[test]
    fn calibrated_work_rounding_is_disclosed_on_work_panels_only() {
        let with_a_wet = |samples: &str| {
            let a_wet = A_WET
                .replace("sample=0,0\nsample=0.001,3\nsample=0.002,0", samples)
                .replace("baseline_offset_n=0,0", "baseline_offset_n=-0.5,0.5")
                .replace("force_gain=1,2", "force_gain=1,1");
            vec![a_wet, A_DRY.to_owned(), B_WET.to_owned()]
        };
        let offset_docs = with_a_wet(
            "sample=0,-0.5\nsample=0.0000123,-0.000000000001\nsample=0.0000234,-0.512345678901",
        );

        let work = inspect(MANIFEST, &offset_docs).unwrap();
        assert!(work.contains(r#""certain_count":0,"possible_count":1"#));
        assert!(work.contains(r#""work_rounded":true"#));
        assert!(work.contains(&format!(
            r#""work_rounding":{}"#,
            string(crate::WORK_ROUNDED_NOTE)
        )));
        assert!(!work.contains("so often"));

        let peak_manifest = MANIFEST
            .replace("probe_tack_work", "probe_tack_max_stress")
            .replace("threshold=20\n", "threshold=20000\n")
            .replace("unit=J/m2", "unit=Pa");
        let peak = inspect(&peak_manifest, &offset_docs).unwrap();
        assert!(peak.contains(r#""certain_count":0,"possible_count":1"#));
        assert!(peak.contains(r#""lo":"0","hi":"499999999999/100000000""#));
        assert!(!peak.contains("work_rounded"));
        assert!(!peak.contains("work_rounding"));
        assert!(!peak.contains("rounded outwards"));

        let honest_docs = with_a_wet("sample=0,-0.5\nsample=0.001,2\nsample=0.002,-0.5");
        let honest = inspect(MANIFEST, &honest_docs).unwrap();
        assert!(honest.contains(r#""certain_count":0,"possible_count":2"#));
        assert!(honest.contains(r#""lo":"9","hi":"25""#));
        assert!(!honest.contains("work_rounded"));
        assert!(!honest.contains("work_rounding"));
        assert!(!honest.contains("rounded outwards"));
    }

    #[test]
    fn peak_panel_succeeds_with_exact_bounds_when_zero_offset_crossing_work_rounds() {
        let a_wet = A_WET.replace(
            "sample=0,0\nsample=0.001,3\nsample=0.002,0",
            "sample=0,-1\nsample=0.001,1.0000000000001\nsample=0.001000000001,-1",
        );
        assert_ne!(a_wet.as_str(), A_WET);
        assert!(a_wet.contains("baseline_offset_n=0,0"));
        assert!(a_wet.contains("force_gain=1,2"));
        let docs = vec![a_wet, A_DRY.to_owned(), B_WET.to_owned()];

        let peak_manifest = MANIFEST
            .replace("probe_tack_work", "probe_tack_max_stress")
            .replace("threshold=20\n", "threshold=20000\n")
            .replace("unit=J/m2", "unit=Pa");
        let peak = inspect(&peak_manifest, &docs).unwrap();
        assert!(peak.contains(r#""certain_count":0,"possible_count":2"#));
        assert!(
            peak.contains(r#""lo":"10000000000001/1000000000","hi":"10000000000001/500000000""#)
        );
        assert!(!peak.contains("work_rounded"));
        assert!(!peak.contains("work_rounding"));
        assert!(!peak.contains("rounded outwards"));
    }
}
