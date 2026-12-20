//! BD-126.06: G-ID-04 pack-level lint arm — ER-V reference card missing §8.4 declared component
//! fields (or carrying only an undecomposed `sigma_R`) refuses `FCHEM-DATA-AXES-MISSING` at lint
//! and `FCHEM-CLM-UNSTATED-UNCERTAINTY` at ER-V use; complete same-lab card passes (CGR-06; §48.2).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::reference_budget::{check_er_v_admissibility, lint_reference_text};
use std::time::Instant;
use support::{Line, b3, emit, workspace};

const PLANTED_MISSING_CALIBRATION: &str = "\
card_id = \"g-id-04-lint-planted-no-cal\"\n\
method = \"dsc\"\n\
reference_scope = \"same_lab\"\n\
offered_for = \"ER-V\"\n\
repeatability = 0.99\n\
specimen_heterogeneity = 0.45\n\
systematic = 0.20\n";

const PLANTED_UNDECOMPOSED_SIGMA_R: &str = "\
card_id = \"g-id-04-lint-planted-sigma-r-only\"\n\
method = \"dma\"\n\
reference_scope = \"same_lab\"\n\
offered_for = \"ER-V\"\n\
sigma_R = 8.38\n";

const HONEST_COMPLETE_SAME_LAB: &str = "\
card_id = \"g-id-04-lint-honest-same-lab\"\n\
method = \"dsc\"\n\
reference_scope = \"same_lab\"\n\
offered_for = \"ER-V\"\n\
repeatability = 0.99\n\
calibration = 1.00\n\
specimen_heterogeneity = 0.45\n\
systematic = 0.20\n";

fn assert_planted_refused(card: &str, stage: &str, started: Instant) -> String {
    let rec = lint_reference_text(card).expect("card parses");
    let lint_err = match rec.lint_refusal.as_ref() {
        None => panic!("planted defect not detected (CGR-06): {stage} admitted card:\n{card}"),
        Some(e) => e,
    };
    assert_eq!(lint_err.rule, Rule::AxesMissing);
    assert_eq!(lint_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    let use_err = match check_er_v_admissibility(&rec) {
        Ok(()) => panic!("planted defect not detected (CGR-06): ER-V admitted refused card:\n{card}"),
        Err(e) => e,
    };
    assert_eq!(use_err.rule, Rule::UnstatedUncertainty);
    assert_eq!(use_err.code(), Some("FCHEM-CLM-UNSTATED-UNCERTAINTY"));
    Line::check("BD-126.06", stage, started)
        .input("card", b3(card.as_bytes()))
        .refused(lint_err)
        .extra("er_v_refusal", format!("\"{}\"", use_err.code().unwrap()))
        .render()
}

#[test]
fn g_id_04_lint_planted_missing_calibration_refuses_lint_and_er_v() {
    let started = Instant::now();
    let line = assert_planted_refused(
        PLANTED_MISSING_CALIBRATION,
        "g-id-04-lint/planted-missing-calibration",
        started,
    );
    emit("bd126_06_g_id_04_lint_missing_cal.jsonl", &[line]);
}

#[test]
fn g_id_04_lint_planted_undecomposed_sigma_r_only_refuses_lint_and_er_v() {
    let started = Instant::now();
    let line = assert_planted_refused(
        PLANTED_UNDECOMPOSED_SIGMA_R,
        "g-id-04-lint/planted-sigma-r-only",
        started,
    );
    emit("bd126_06_g_id_04_lint_sigma_r.jsonl", &[line]);
}

#[test]
fn g_id_04_lint_honest_complete_same_lab_budget_passes() {
    let started = Instant::now();
    let rec = lint_reference_text(HONEST_COMPLETE_SAME_LAB).expect("parses");
    assert!(
        rec.admitted_for_er_v() && rec.lint_refusal.is_none(),
        "expected PASS on honest same-lab card, got {:?}\ncard:\n{HONEST_COMPLETE_SAME_LAB}",
        rec.lint_refusal
    );
    check_er_v_admissibility(&rec).expect("ER-V passes on honest same-lab card");
    let line = Line::check("BD-126.06", "g-id-04-lint/honest-complete-same-lab", started)
        .input("card", b3(HONEST_COMPLETE_SAME_LAB.as_bytes()))
        .render();
    emit("bd126_06_g_id_04_lint_honest.jsonl", &[line]);
}

#[test]
fn g_id_04_lint_contract_entry_names_arm_and_existing_tests() {
    let contract = std::fs::read_to_string(workspace().join("crates/fchem-packs/CONTRACT.md"))
        .expect("read CONTRACT.md");
    let row = contract
        .lines()
        .find(|l| l.starts_with("| G-ID-04 lint arm (BD-126.06) |"))
        .expect("CONTRACT.md missing G-ID-04 lint arm (BD-126.06) conformance row");
    assert!(row.contains("sigma_R") || row.contains("σ_R"), "row must name planted cards: {row}");
    let src = include_str!("g_id_04_lint.rs");
    for test_fn in [
        "g_id_04_lint_planted_missing_calibration_refuses_lint_and_er_v",
        "g_id_04_lint_planted_undecomposed_sigma_r_only_refuses_lint_and_er_v",
        "g_id_04_lint_honest_complete_same_lab_budget_passes",
    ] {
        assert!(row.contains(&format!("`tests/g_id_04_lint.rs::{test_fn}`")), "missing {test_fn} in {row}");
        assert!(src.contains(&format!("fn {test_fn}()")), "missing fn {test_fn}");
        assert!(!src.contains(&format!("#[ignore]\nfn {test_fn}()")), "{test_fn} ignored");
    }
}
