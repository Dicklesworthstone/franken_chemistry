//! Read the historical G-DATA-91 delivery receipt with the BD-063 classifier.
//! This test has no effect on the M0 denominator or the admission of later revisions.
use super::*;
use crate::journey::log::validate_log_line;

const CANDIDATE: &str = "0a3387f4153c7adf01a372911e5df5d0427b70d5";
const RECORD: &str = include_str!("../../../docs/delivery/BD-555/gate_evidence.json");
const LOG: &str = include_str!("../../../docs/delivery/BD-555/log.jsonl");
const FILE: &str = "docs/delivery/BD-555/log.jsonl";

fn stages() -> BTreeMap<String, JsonValue> {
    let mut stages = BTreeMap::new();
    for (i, line) in LOG.lines().enumerate() {
        assert!(validate_log_line(i + 1, line).is_empty(), "line {}", i + 1);
        let data = parse_json_strict(line).unwrap();
        let row = data.as_object().unwrap();
        assert_eq!(jstr(row, "git_rev"), Some(CANDIDATE));
        assert_eq!(jstr(row, "outcome"), Some("PASS"));
        assert_eq!(jstr(row, "crate"), Some("fchem-packs"));
        let name = jstr(row, "stage").unwrap().to_owned();
        assert!(stages.insert(name, data).is_none());
    }
    stages
}

#[test]
fn gate_record() {
    let start = Instant::now();
    let record = parse_json_strict(RECORD).unwrap();
    let root = record.as_object().unwrap();
    let evidence = parse_evidence_json(root);
    assert_eq!(evidence.commit, CANDIDATE);
    assert_eq!(evidence.artefact_digest, b3::digest(LOG.as_bytes()));
    assert_eq!(jstr(root, "schema"), Some("fchem.gate-arm-record.v1"));
    assert_eq!(jstr(root, "gate_id"), Some("G-DATA-91"));
    assert_eq!(jstr(root, "artefact"), Some(FILE));
    assert_eq!(
        jstr(root, "fchem_ledger"),
        Some(crate::plan::consequences::BD610_LEDGER_MARKER)
    );
    let run = root["last_run"].as_object().unwrap();
    assert_eq!(jstr(run, "commit"), Some(CANDIDATE));
    assert_eq!(jstr(run, "gate_rev"), Some(CANDIDATE));
    assert_eq!(jstr(run, "outcome"), Some("PASS"));
    let stages = stages();
    let arms = root["arms"].as_array().unwrap();
    assert_eq!(arms.len(), 4);
    for (name, negative, positive) in [
        ("Event key", "old-key", "honest-scans"),
        ("Groupings", "merged-groupings", "honest-groupings"),
        ("Reprint", "reprint-counted", "honest-reprint"),
        (
            "Split",
            "split-shared-calibration, split-two-scans",
            "honest-shared-calibration, honest-two-scans",
        ),
    ] {
        let arm = arms
            .iter()
            .filter_map(JsonValue::as_object)
            .find(|a| jstr(a, "arm_id") == Some(name))
            .expect(name);
        for (direction, expected, labels) in
            [("planted", "FAIL", negative), ("honest", "PASS", positive)]
        {
            let result = arm[direction].as_object().unwrap();
            assert_eq!(
                jstr(result, "outcome"),
                Some(expected),
                "{name} {direction}"
            );
            assert_eq!(jstr(result, "commit"), Some(CANDIDATE));
            assert_eq!(jstr(result, "date"), Some(evidence.date.as_str()));
            assert_eq!(jstr(result, "artefact"), Some(FILE));
            assert_eq!(jstr(result, "value"), Some(labels));
            let lines = result["lines"].as_object().unwrap();
            let tests = result["tests"].as_array().unwrap();
            assert_eq!(lines.len(), labels.split(", ").count());
            for stage in labels.split(", ") {
                let entry = stages[stage].as_object().unwrap();
                let fixture = entry["inputs"].as_object().unwrap();
                assert_eq!(
                    jstr(fixture, "fixture").unwrap(),
                    jstr(run, "fixture_rev").unwrap()
                );
                let bead = if name == "Split" {
                    "BD-555.06"
                } else {
                    "BD-555.05"
                };
                assert_eq!(jstr(entry, "bead"), Some(bead));
                let cut = (name == "Split" && direction == "planted")
                    .then_some("FCHEM-DATA-SPLIT-CUTS-GROUP");
                assert_eq!(jstr(entry, "refusal"), cut);
                let test = if name == "Split" && direction == "honest" {
                    "honest_splits".to_owned()
                } else {
                    stage.replace('-', "_")
                };
                let key = format!("crates/fchem-packs/tests/measurement_events.rs::{test}");
                assert!(tests.iter().any(|v| v.as_str() == Some(&key)));
                let hash = lines[stage].as_str().unwrap();
                assert!(
                    LOG.split_inclusive('\n')
                        .any(|line| line.contains(&format!("\"stage\":\"{stage}\""))
                            && b3::digest(line.as_bytes()) == hash),
                    "{stage}"
                );
            }
        }
    }
    let classify = |record: &EvidenceRecord| {
        classify_gate_evidence(
            "G-DATA-91",
            Some(record),
            Some(CANDIDATE),
            IsaBranch::SingleIsa,
            false,
        )
    };
    assert_eq!(classify(&evidence), (GateDisposition::CriterionMet, vec![]));
    let mut stale = evidence.clone();
    stale.commit = "8e59a6c7d6cfdafa17c817990309424e8bb6cec9".to_owned();
    assert_eq!(classify(&stale), (GateDisposition::Pending, vec![]));
    for (stage, status) in [("gate-record", "PASS"), ("gate-record-stale", "PENDING")] {
        let line = RunLine::check("BD-555.08", stage, start)
            .input("record", b3::digest(RECORD.as_bytes()))
            .input("log", evidence.artefact_digest.clone())
            .extra("gate_status", format!("\"{status}\""))
            .extra("candidate", format!("\"{CANDIDATE}\""))
            .render()
            .unwrap();
        println!("{line}");
    }
}
