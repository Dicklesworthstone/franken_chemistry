//! BD-126.03: G-ID-04 pack-level lint over declared §8.4 uncertainty-component fields (R1P-096).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::reference_budget::{
    CROSS_LAB_EXTRA_FIELDS, SAME_LAB_COMPONENT_FIELDS, check_er_v_admissibility, lint_reference_text,
};
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed, workspace};

const SEED_BD_126_03: u64 = 0xBD12_6003_2026_1220;

fn same_lab_lines(method: &str) -> Vec<(String, String)> {
    vec![
        ("card_id".to_owned(), format!("\"ref-{method}-same\"")),
        ("method".to_owned(), format!("\"{method}\"")),
        ("reference_scope".to_owned(), "\"same_lab\"".to_owned()),
        ("offered_for".to_owned(), "\"ER-V\"".to_owned()),
        ("repeatability".to_owned(), "0.99".to_owned()),
        ("calibration".to_owned(), "1.00".to_owned()),
        ("specimen_heterogeneity".to_owned(), "0.45".to_owned()),
        ("systematic".to_owned(), "0.20".to_owned()),
    ]
}

fn cross_lab_lines(method: &str) -> Vec<(String, String)> {
    let mut lines = same_lab_lines(method);
    lines[0].1 = format!("\"ref-{method}-cross\"");
    lines[2].1 = "\"cross_lab\"".to_owned();
    lines.push(("between_lab".to_owned(), "1.57".to_owned()));
    lines.push(("transfer_design".to_owned(), "\"FAA-TC-15-28-5lab-ILS\"".to_owned()));
    lines
}

fn render(lines: &[(String, String)]) -> String {
    lines.iter().map(|(k, v)| format!("{k} = {v}\n")).collect()
}

fn assert_no_query_code(code: Option<&str>, ctx: &str) {
    assert_ne!(code, Some("FCHEM-ID-MISSING-AXIS"), "{ctx}");
    assert_ne!(code, Some("FCHEM-ID-REFERENCE-SCOPE"), "{ctx}");
}

#[test]
fn bd_126_03_unit_same_lab_cross_lab_sigma_r_only_open_id_04_and_no_measurement_model() {
    let started = Instant::now();
    let mut logs = Vec::new();

    // Complete same-lab DSC reference passes lint and ER-V admissibility.
    let dsc_same = render(&same_lab_lines("dsc"));
    let rec = lint_reference_text(&dsc_same).expect("parses");
    assert!(rec.admitted_for_er_v() && rec.lint_refusal.is_none());
    check_er_v_admissibility(&rec).expect("ER-V admitted");
    logs.push(
        Line::check("BD-126.03", "reference/same-lab/complete", started)
            .input("card", b3(dsc_same.as_bytes()))
            .render(),
    );

    // Missing calibration component refuses FCHEM-DATA-AXES-MISSING at lint, FCHEM-CLM-UNSTATED-UNCERTAINTY at ER-V.
    let no_cal: Vec<_> = same_lab_lines("dma")
        .into_iter()
        .filter(|(k, _)| k != "calibration")
        .collect();
    let rec = lint_reference_text(&render(&no_cal)).expect("parses");
    assert!(!rec.admitted_for_er_v());
    let lint_err = rec.lint_refusal.as_ref().expect("lint refusal");
    assert_eq!(lint_err.rule, Rule::AxesMissing);
    assert_eq!(lint_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert_no_query_code(lint_err.code(), "missing-cal");
    assert!(lint_err.reason.contains("calibration"));
    let use_err = check_er_v_admissibility(&rec).expect_err("ER-V use must refuse");
    assert_eq!(use_err.rule, Rule::UnstatedUncertainty);
    assert_eq!(use_err.code(), Some("FCHEM-CLM-UNSTATED-UNCERTAINTY"));
    assert_no_query_code(use_err.code(), "er-v-use");
    logs.push(
        Line::check("BD-126.03", "reference/same-lab/missing-calibration", started)
            .input("card", b3(render(&no_cal).as_bytes()))
            .refused(lint_err)
            .render(),
    );

    // Single undecomposed sigma_R field never satisfies the component fields.
    let sigma_r_only = "\
card_id = \"ref-sigma-r-only\"\n\
method = \"dma\"\n\
reference_scope = \"same_lab\"\n\
offered_for = \"ER-V\"\n\
sigma_R = 8.38\n";
    let rec = lint_reference_text(sigma_r_only).expect("parses");
    let lint_err = rec.lint_refusal.as_ref().expect("sigma_R-only must refuse");
    assert_eq!(lint_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert!(lint_err.reason.contains("sigma_R"));
    assert_eq!(
        check_er_v_admissibility(&rec).expect_err("ER-V").code(),
        Some("FCHEM-CLM-UNSTATED-UNCERTAINTY")
    );

    // Cross-lab DMA complete passes; without between_lab refuses.
    let dma_cross = render(&cross_lab_lines("dma"));
    let rec = lint_reference_text(&dma_cross).expect("parses");
    assert!(rec.admitted_for_er_v());
    check_er_v_admissibility(&rec).expect("complete cross-lab DMA admitted");

    let no_bl: Vec<_> = cross_lab_lines("dma")
        .into_iter()
        .filter(|(k, _)| k != "between_lab")
        .collect();
    let rec = lint_reference_text(&render(&no_bl)).expect("parses");
    assert_eq!(
        rec.lint_refusal.as_ref().and_then(|r| r.code()),
        Some("FCHEM-DATA-AXES-MISSING")
    );
    assert_eq!(
        check_er_v_admissibility(&rec).expect_err("ER-V").code(),
        Some("FCHEM-CLM-UNSTATED-UNCERTAINTY")
    );

    // OPEN-ID-04: DSC offered cross-lab refuses even with between_lab declared.
    let dsc_cross = render(&cross_lab_lines("dsc"));
    let rec = lint_reference_text(&dsc_cross).expect("parses");
    let dsc_err = rec.lint_refusal.as_ref().expect("DSC cross-lab must refuse under OPEN-ID-04");
    assert_eq!(dsc_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert_no_query_code(dsc_err.code(), "open-id-04");
    assert_eq!(
        check_er_v_admissibility(&rec).expect_err("ER-V").code(),
        Some("FCHEM-CLM-UNSTATED-UNCERTAINTY")
    );

    // R1P-096 source audit: reference_budget.rs never imports or constructs MeasurementModel.
    let src = std::fs::read_to_string(
        workspace().join("crates/fchem-packs/src/lint/reference_budget.rs"),
    )
    .expect("read reference_budget.rs");
    let code_only: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !code_only.contains("MeasurementModel") && !code_only.contains("fchem_specimen"),
        "R1P-096 violation: reference_budget.rs must never touch MeasurementModel"
    );

    emit("bd126_03_unit.jsonl", &logs);
}

#[test]
fn bd_126_03_property_remove_any_component_and_field_order_invariance() {
    let started = Instant::now();
    let master = master_seed(SEED_BD_126_03);
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let is_cross = rng.chance(50);
        let mut lines = if is_cross {
            cross_lab_lines("dma")
        } else {
            same_lab_lines(if rng.chance(50) { "dsc" } else { "dma" })
        };
        rng.shuffle(&mut lines);
        let pass_text = render(&lines);
        let rec = lint_reference_text(&pass_text).expect("parses");
        assert!(
            rec.admitted_for_er_v() && rec.lint_refusal.is_none(),
            "seed={seed} scope={} complete card failed: {:?}",
            rec.scope.as_str(),
            rec.lint_refusal
        );
        check_er_v_admissibility(&rec).expect("complete card ER-V passes");

        let mut required: Vec<&str> = SAME_LAB_COMPONENT_FIELDS.to_vec();
        if is_cross {
            required.extend(CROSS_LAB_EXTRA_FIELDS);
        }
        let drop_field = required[rng.index(required.len())];
        let dropped: Vec<_> = lines.into_iter().filter(|(k, _)| k != drop_field).collect();
        let fail_text = render(&dropped);
        let rec = lint_reference_text(&fail_text).expect("parses");
        let lint_err = rec.lint_refusal.as_ref().unwrap_or_else(|| {
            panic!("seed={seed} scope={} dropped `{drop_field}` passed:\n{fail_text}", rec.scope.as_str())
        });
        assert_eq!(lint_err.code(), Some("FCHEM-DATA-AXES-MISSING"), "seed={seed}");
        assert_no_query_code(lint_err.code(), drop_field);
        let use_err = check_er_v_admissibility(&rec).expect_err("ER-V use must refuse");
        assert_eq!(use_err.code(), Some("FCHEM-CLM-UNSTATED-UNCERTAINTY"), "seed={seed}");
    }
    let line = Line::check("BD-126.03", "reference/property/256", started)
        .input("seed", b3(format!("{master:016x}").as_bytes()))
        .extra("seed", format!("\"0x{master:016x}\""))
        .extra("cases", CASES.to_string())
        .render();
    emit("bd126_03_property.jsonl", &[line]);
}
