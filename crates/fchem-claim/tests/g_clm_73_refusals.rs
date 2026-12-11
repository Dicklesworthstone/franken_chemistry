//! `BD-452.09` (`G-CLM-73` double-count `PD-174` & mis-scaling arms in both directions),
//! `G-CLM-73` CGR-06 five-arm meta-test, and `BD-452.11` gate-record schema & stale-binding check
//! (`§6.7`, `§6.9`, `§29.6`, `§47.5 CGR-06`, `§48.2`, `§49.3 rule 2`, `§50.0`, `§50.2`, `ADR-073`).

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetUnit, SensitivityRef, SourceContribution, SourceGraph, SourceNode, SourceScope,
    UncertaintyKind, UncertaintySourceId, compile_budget,
};
use fchem_claim::refusal::RefusalCode;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{CheckLine, b3, json_str, maybe_emit_bd452_log_line};

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid source id")
}

/// Planted `PD-174` arm (`G-CLM-73`, `BD-452.09`): a discrepancy fit (`SD = 2.39` from model `2.0`
/// and reference `1.31`) that re-adds reference noise `1.31` (naive `2.73`) MUST refuse
/// `FCHEM-CLM-SOURCE-DOUBLE-COUNT`.
#[test]
fn g_clm_73_pd174_planted_readded_reference_noise_refuses() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();
    let fitted_sd = (2.0_f64 * 2.0 + 1.31_f64 * 1.31).sqrt(); // 2.390837...
    let naive_readded = (fitted_sd * fitted_sd + 1.31_f64 * 1.31).sqrt(); // 2.726206...

    let mut g = SourceGraph::new();
    let s_ref = sid("ref:calorimetry-noise");
    let s_disc = sid("disc:fitted-on-noisy-refs");
    g.add_source(
        SourceNode::stated(
            s_ref.clone(),
            SourceScope::MeasurementNoise,
            UncertaintyKind::StandardUncertainty,
            k.clone(),
            1.31,
        )
        .unwrap(),
    )
    .unwrap();
    g.add_source(
        SourceNode::stated(
            s_disc.clone(),
            SourceScope::ModelDiscrepancy,
            UncertaintyKind::DiscrepancySet,
            k.clone(),
            fitted_sd,
        )
        .unwrap()
        .with_contained([s_ref.clone()])
        .unwrap(),
    )
    .unwrap();

    let res = compile_budget(
        &g,
        &[
            SourceContribution::new(s_disc, s1.clone(), UncertaintyKind::DiscrepancySet),
            SourceContribution::new(s_ref, s1, UncertaintyKind::StandardUncertainty),
        ],
        &k,
    );
    let refusal = match res {
        Ok(budget) => panic!(
            "planted defect not detected (CGR-06): PD-174 double-count (fitted={fitted_sd:.4}, \
             re-added=1.31, naive={naive_readded:.4}) was accepted as {budget:?}; expected \
             FCHEM-CLM-SOURCE-DOUBLE-COUNT"
        ),
        Err(r) => r,
    };
    assert_eq!(
        refusal.code,
        RefusalCode::SourceDoubleCount,
        "PD-174 fixture (fitted={fitted_sd:.4}, re-added=1.31): expected FCHEM-CLM-SOURCE-DOUBLE-COUNT, got {}",
        refusal.code
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.09",
            stage: "g-clm-73/pd174/planted-double-count".to_owned(),
            inputs: vec![(
                "fixture".to_owned(),
                b3(b"pd174-planted;fitted=2.39;readded=1.31;naive=2.73"),
            )],
            outcome: "FAIL",
            refusal: Some(RefusalCode::SourceDoubleCount.as_str()),
            extra: vec![
                ("fitted_sd".to_owned(), format!("{fitted_sd:.6}")),
                ("readded_ref_sd".to_owned(), "1.310000".to_owned()),
                ("naive_double_count_sd".to_owned(), format!("{naive_readded:.6}")),
            ],
            started,
        }
        .render(),
    );
}

/// Honest `PD-174` arm (`G-CLM-73`, `BD-452.09`): the fitted discrepancy (`2.39`) without re-adding
/// its contained reference noise stands at `2.390837...`.
#[test]
fn g_clm_73_pd174_honest_fitted_discrepancy_2_39_stands() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();
    let fitted_sd = (2.0_f64 * 2.0 + 1.31_f64 * 1.31).sqrt();

    let mut g = SourceGraph::new();
    let s_ref = sid("ref:calorimetry-noise");
    let s_disc = sid("disc:fitted-on-noisy-refs");
    g.add_source(
        SourceNode::stated(
            s_ref.clone(),
            SourceScope::MeasurementNoise,
            UncertaintyKind::StandardUncertainty,
            k.clone(),
            1.31,
        )
        .unwrap(),
    )
    .unwrap();
    g.add_source(
        SourceNode::stated(
            s_disc.clone(),
            SourceScope::ModelDiscrepancy,
            UncertaintyKind::DiscrepancySet,
            k.clone(),
            fitted_sd,
        )
        .unwrap()
        .with_contained([s_ref])
        .unwrap(),
    )
    .unwrap();

    let budget = compile_budget(
        &g,
        &[SourceContribution::new(
            s_disc,
            s1,
            UncertaintyKind::DiscrepancySet,
        )],
        &k,
    )
    .expect("honest fitted discrepancy 2.39 must stand");
    let got = budget.discrepancy_bound().unwrap();
    assert!(
        (got - fitted_sd).abs() < 1e-12 && (got - 2.39).abs() < 0.005,
        "honest PD-174 fitted discrepancy expected ~2.39, got {got:.6}"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.09",
            stage: "g-clm-73/pd174/honest".to_owned(),
            inputs: vec![("fixture".to_owned(), b3(b"pd174-honest;fitted=2.39"))],
            outcome: "PASS",
            refusal: None,
            extra: vec![("discrepancy_sd".to_owned(), format!("{got:.6}"))],
            started,
        }
        .render(),
    );
}

/// Planted mis-scaling arm (`G-CLM-73`, `BD-452.09`): BOTH a sensitivity in the wrong unit (`Pa/K`)
/// AND a unit rescale (`K -> mK`) without the matching sensitivity rescale refuse
/// `FCHEM-CLM-UNIT-SENSITIVITY`.
#[test]
fn g_clm_73_mis_scaling_planted_wrong_unit_and_unmatched_rescale_refuse() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let mk = BudgetUnit::parse("mK").unwrap();
    let s = sid("sensor:t0");

    // Planted fixture A: wrong sensitivity unit Pa/K on a K -> K budget.
    let mut g_k = SourceGraph::new();
    g_k.add_source(
        SourceNode::stated(
            s.clone(),
            SourceScope::Calibration,
            UncertaintyKind::StandardUncertainty,
            k.clone(),
            2.0,
        )
        .unwrap(),
    )
    .unwrap();
    let wrong_unit = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::with_declared_unit(1.0, "Pa/K", k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    );
    let r_wrong = match wrong_unit {
        Ok(b) => panic!(
            "planted defect not detected (CGR-06): wrong sensitivity unit Pa/K accepted as {b:?}; \
             expected FCHEM-CLM-UNIT-SENSITIVITY"
        ),
        Err(r) => r,
    };
    assert_eq!(r_wrong.code, RefusalCode::UnitSensitivity);

    // Planted fixture B: source rescaled to mK (2000 mK) without rescaling K/K sensitivity.
    let mut g_mk = SourceGraph::new();
    g_mk.add_source(
        SourceNode::stated(
            s.clone(),
            SourceScope::Calibration,
            UncertaintyKind::StandardUncertainty,
            mk,
            2000.0,
        )
        .unwrap(),
    )
    .unwrap();
    let unmatched = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s,
            SensitivityRef::new(1.0, k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    );
    let r_unmatched = match unmatched {
        Ok(b) => panic!(
            "planted defect not detected (CGR-06): unmatched unit rescale (mK source with K/K \
             sensitivity) accepted as {b:?}; expected FCHEM-CLM-UNIT-SENSITIVITY"
        ),
        Err(r) => r,
    };
    assert_eq!(r_unmatched.code, RefusalCode::UnitSensitivity);

    // Planted fixture C (SM-1 B1): declared sensitivity unit `"K/K"` (scale 1/1) on `(K, mK)`
    // (expected scale 1000/1) MUST refuse FCHEM-CLM-UNIT-SENSITIVITY without silent coercion.
    let declared_scale_mismatch = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            sid("sensor:t0"),
            SensitivityRef::with_declared_unit(1.0, "K/K", k.clone(), BudgetUnit::parse("mK").unwrap())
                .unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    );
    let r_decl = match declared_scale_mismatch {
        Ok(b) => panic!(
            "planted defect not detected (CGR-06): declared K/K scale mismatch on (K, mK) \
             accepted as {b:?}; expected FCHEM-CLM-UNIT-SENSITIVITY"
        ),
        Err(r) => r,
    };
    assert_eq!(r_decl.code, RefusalCode::UnitSensitivity);

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.09",
            stage: "g-clm-73/mis-scaling/planted-unit-mismatch".to_owned(),
            inputs: vec![(
                "fixture".to_owned(),
                b3(b"mis-scaling-planted;wrong_unit=Pa/K;unmatched_rescale=mK_vs_K/K"),
            )],
            outcome: "FAIL",
            refusal: Some(RefusalCode::UnitSensitivity.as_str()),
            extra: vec![
                ("wrong_unit_declared".to_owned(), json_str("Pa/K")),
                ("unmatched_source_unit".to_owned(), json_str("mK")),
                ("unmatched_sens_unit".to_owned(), json_str("K/K")),
            ],
            started,
        }
        .render(),
    );
}

/// Honest mis-scaling control (`G-CLM-73`, `BD-452.09`): a matched unit + sensitivity rescale
/// (`2000 mK` with `0.001 K/mK`) passes and yields the exact same `2.0 K` budget as `2.0 K` with
/// `1.0 K/K`.
#[test]
fn g_clm_73_mis_scaling_honest_matched_rescale_passes() {
    let started = Instant::now();
    let k = BudgetUnit::parse("K").unwrap();
    let mk = BudgetUnit::parse("mK").unwrap();
    let s = sid("sensor:t0");

    let mut g_k = SourceGraph::new();
    g_k.add_source(
        SourceNode::stated(
            s.clone(),
            SourceScope::Calibration,
            UncertaintyKind::StandardUncertainty,
            k.clone(),
            2.0,
        )
        .unwrap(),
    )
    .unwrap();
    let base = compile_budget(
        &g_k,
        &[SourceContribution::new(
            s.clone(),
            SensitivityRef::new(1.0, k.clone(), k.clone()).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .unwrap()
    .standard_sd()
    .unwrap();

    let mut g_mk = SourceGraph::new();
    g_mk.add_source(
        SourceNode::stated(
            s.clone(),
            SourceScope::Calibration,
            UncertaintyKind::StandardUncertainty,
            mk.clone(),
            2000.0,
        )
        .unwrap(),
    )
    .unwrap();
    let matched = compile_budget(
        &g_mk,
        &[SourceContribution::new(
            s,
            SensitivityRef::new(0.001, k.clone(), mk).unwrap(),
            UncertaintyKind::StandardUncertainty,
        )],
        &k,
    )
    .expect("matched rescale (mK + K/mK) must pass")
    .standard_sd()
    .unwrap();
    assert!(
        (matched - base).abs() < 1e-12 && (matched - 2.0).abs() < 1e-12,
        "matched rescale expected 2.0 K (base={base:.6}), got {matched:.6}"
    );

    maybe_emit_bd452_log_line(
        &CheckLine {
            bead: "BD-452.09",
            stage: "g-clm-73/mis-scaling/honest".to_owned(),
            inputs: vec![(
                "fixture".to_owned(),
                b3(b"mis-scaling-honest;2000mK*0.001K/mK=2.0K"),
            )],
            outcome: "PASS",
            refusal: None,
            extra: vec![
                ("base_sd_k".to_owned(), format!("{base:.6}")),
                ("matched_rescaled_sd_k".to_owned(), format!("{matched:.6}")),
            ],
            started,
        }
        .render(),
    );
}

/// All five `G-CLM-73` arms in both directions (`CGR-06`; `BD-452.07`, `.08`, `.09`).
const G_CLM_73_ARMS: &[(&str, &str, &str)] = &[
    (
        "G-CLM-73 shared anchor",
        "tests/g_clm_73_cancellation.rs::g_clm_73_shared_anchor_planted_anchor_as_independent_fails",
        "tests/g_clm_73_cancellation.rs::g_clm_73_shared_anchor_honest_cancels_to_0_71_k",
    ),
    (
        "G-CLM-73 independent anchors",
        "tests/g_clm_73_cancellation.rs::g_clm_73_independent_anchors_planted_cancelled_fails",
        "tests/g_clm_73_cancellation.rs::g_clm_73_independent_anchors_honest_stays_14_16_k",
    ),
    (
        "G-CLM-73 covariance deletion",
        "tests/g_clm_73_pd173.rs::g_clm_73_pd173_planted_deletion_narrows_fixed_and_1000_seeded_fails",
        "tests/g_clm_73_pd173.rs::g_clm_73_pd173_honest_deletion_never_narrows_fixed_and_1000_seeded_passes",
    ),
    (
        "G-CLM-73 double count",
        "tests/g_clm_73_refusals.rs::g_clm_73_pd174_planted_readded_reference_noise_refuses",
        "tests/g_clm_73_refusals.rs::g_clm_73_pd174_honest_fitted_discrepancy_2_39_stands",
    ),
    (
        "G-CLM-73 mis-scaling",
        "tests/g_clm_73_refusals.rs::g_clm_73_mis_scaling_planted_wrong_unit_and_unmatched_rescale_refuse",
        "tests/g_clm_73_refusals.rs::g_clm_73_mis_scaling_honest_matched_rescale_passes",
    ),
];

fn assert_registered_unignored(crate_root: &Path, spec: &str) {
    let (file, func) = spec
        .split_once("::")
        .expect("arm spec must be <file>::<fn>");
    let text = std::fs::read_to_string(crate_root.join(file))
        .unwrap_or_else(|e| panic!("cannot read {file}: {e}"));
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let fn_prefix = format!("fn {func}(");
    let idx = lines
        .iter()
        .position(|l| l.starts_with(&fn_prefix))
        .unwrap_or_else(|| panic!("G-CLM-73 meta-test: missing function `{spec}`"));
    let mut saw_test = false;
    for back in (idx.saturating_sub(5)..idx).rev() {
        let line = lines[back];
        if line == "#[test]" {
            saw_test = true;
        }
        assert!(
            !line.starts_with("#[ignore"),
            "G-CLM-73 CGR-06 violation: `{spec}` must NOT be #[ignore]d"
        );
        if !line.starts_with("#[") && !line.starts_with("//") && !line.is_empty() {
            break;
        }
    }
    assert!(saw_test, "G-CLM-73 meta-test: `{spec}` lacks #[test]");
}

/// `G-CLM-73` CGR-06 meta-test (`BD-452.07`, `.08`, `.09`): confirms all five arms exist in both
/// directions (10 `#[test]` functions) and NONE is `#[ignore]`d.
#[test]
fn g_clm_73_meta_all_five_arms_registered_and_unignored() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(G_CLM_73_ARMS.len(), 5);
    for (row, planted, honest) in G_CLM_73_ARMS {
        assert_registered_unignored(crate_root, planted);
        assert_registered_unignored(crate_root, honest);
        let contract =
            std::fs::read_to_string(crate_root.join("CONTRACT.md")).expect("read CONTRACT.md");
        assert!(
            contract.contains(&format!("| {row} |")),
            "CONTRACT.md missing §48.2 conformance row `{row}`"
        );
    }
}

/// Compute the deterministic BLAKE3 execution-input digest covering every `fchem-claim` budget
/// source, test arm, and `CONTRACT.md` input that `G-CLM-73` reads (`§50.0`, `BD-452.11`).
fn compute_g_clm_73_execution_input_digest(crate_root: &Path) -> String {
    const INPUT_FILES: &[&str] = &[
        "CONTRACT.md",
        "src/budget/compile.rs",
        "src/budget/grant_tests.rs",
        "src/budget/mod.rs",
        "src/budget/source.rs",
        "src/budget/units.rs",
        "src/claim/mod.rs",
        "src/permission/grant.rs",
        "src/permission/implication.rs",
        "src/permission/mod.rs",
        "src/refusal.rs",
        "tests/budget_core.rs",
        "tests/budget_properties.rs",
        "tests/e2e_j0_touch_budget.rs",
        "tests/g_clm_73_cancellation.rs",
        "tests/g_clm_73_pd173.rs",
        "tests/g_clm_73_refusals.rs",
        "tests/support/mod.rs",
    ];
    let mut payload = Vec::new();
    for rel in INPUT_FILES {
        let bytes = std::fs::read(crate_root.join(rel))
            .unwrap_or_else(|e| panic!("cannot hash G-CLM-73 input `{rel}`: {e}"));
        let digest = b3(&bytes);
        payload.extend_from_slice(rel.as_bytes());
        payload.push(b'\t');
        payload.extend_from_slice(digest.as_bytes());
        payload.push(b'\n');
    }
    b3(&payload)
}

#[derive(Debug, PartialEq, Eq)]
enum GateRecordStatus {
    Pass,
    PendingStale(String),
    Incomplete(String),
}

fn extract_json_string_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\": \"");
    let start = json.find(&needle)? + needle.len();
    let rest = &json[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn is_valid_calendar_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u32>() else {
        return false;
    };
    if !(2020..=2100).contains(&year) || !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if leap { 29 } else { 28 },
        _ => return false,
    };
    day <= max_day
}

/// Validate a `G-CLM-73` gate record (`G-CLM-73.md` + `gate_evidence.json`) against candidate
/// revision and/or verified execution-input digest (`BD-452.11`, `§49.3 rule 2`, `§50.0`,
/// `INV-WEDGE-04`).
///
/// When `strict_commit` is `None`, live candidate binding is enforced via the verified
/// `execution_input_digest` plus a valid matching 40-hex `commit` in both `md` and `json` so
/// committing receipts or unrelated files never stales the record, while any edit to an input file
/// fails closed as `PendingStale`. Pass `Some(commit)` to assert a specific revision (e.g., the
/// stale-copy negative arm).
fn validate_g_clm_73_record(
    md_text: &str,
    json_text: &str,
    strict_commit: Option<&str>,
    expected_input_digest: &str,
) -> GateRecordStatus {
    // 1. Required BD-063 JSON schema, metadata, date, and candidate binding.
    if extract_json_string_field(json_text, "schema") != Some("fchem.gate-arm-record.v1") {
        return GateRecordStatus::Incomplete("missing schema fchem.gate-arm-record.v1".to_owned());
    }
    if extract_json_string_field(json_text, "bead") != Some("BD-452") {
        return GateRecordStatus::Incomplete("missing or wrong bead field (expected BD-452)".to_owned());
    }
    if extract_json_string_field(json_text, "crate") != Some("fchem-claim") {
        return GateRecordStatus::Incomplete("missing or wrong crate field (expected fchem-claim)".to_owned());
    }
    if extract_json_string_field(json_text, "outcome") != Some("PASS") {
        return GateRecordStatus::Incomplete("gate_evidence.json outcome is not PASS".to_owned());
    }
    let Some(date) = extract_json_string_field(json_text, "date") else {
        return GateRecordStatus::Incomplete("missing date field".to_owned());
    };
    if !is_valid_calendar_date(date) {
        return GateRecordStatus::Incomplete(format!("invalid calendar date `{date}`"));
    }
    let Some(bound_commit) = extract_json_string_field(json_text, "commit") else {
        return GateRecordStatus::Incomplete("missing commit field".to_owned());
    };
    if bound_commit.len() != 40
        || !bound_commit
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return GateRecordStatus::Incomplete(format!("invalid 40-hex commit `{bound_commit}`"));
    }
    if !md_text.contains(bound_commit) {
        return GateRecordStatus::PendingStale(format!(
            "markdown record does not bind json commit `{bound_commit}`"
        ));
    }
    if let Some(exp) = strict_commit
        && bound_commit != exp
    {
        return GateRecordStatus::PendingStale(format!(
            "record bound to `{bound_commit}`, candidate is `{exp}` (PENDING)"
        ));
    }
    let Some(bound_digest) = extract_json_string_field(json_text, "execution_input_digest") else {
        return GateRecordStatus::Incomplete("missing execution_input_digest".to_owned());
    };
    if bound_digest != expected_input_digest || !md_text.contains(expected_input_digest) {
        return GateRecordStatus::PendingStale(format!(
            "execution_input_digest mismatch: record=`{bound_digest}` live=`{expected_input_digest}` (PENDING)"
        ));
    }

    // 2. All 5 G-CLM-73 arms in both directions with test names and exact outcome counts.
    for (row, planted, honest) in G_CLM_73_ARMS {
        let planted_fn = planted.split("::").nth(1).unwrap();
        let honest_fn = honest.split("::").nth(1).unwrap();
        if !md_text.contains(planted_fn) || !md_text.contains(honest_fn) {
            return GateRecordStatus::Incomplete(format!(
                "missing planted or honest test for `{row}` in G-CLM-73.md"
            ));
        }
        if !json_text.contains(planted_fn) || !json_text.contains(honest_fn) {
            return GateRecordStatus::Incomplete(format!(
                "missing planted or honest test for `{row}` in gate_evidence.json"
            ));
        }
    }
    for required_md in [
        "PD-173",
        "PD-174",
        "ADR-073",
        "BD-453",
        "BD-454",
        "conservative sum over unknown dependence",
        "ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)",
    ] {
        if !md_text.contains(required_md) {
            return GateRecordStatus::Incomplete(format!(
                "G-CLM-73.md missing required clause `{required_md}`"
            ));
        }
    }
    let expected_arms = G_CLM_73_ARMS.len();
    let planted_fail_count = json_text.matches("\"planted_outcome\": \"FAIL\"").count();
    let honest_pass_count = json_text.matches("\"honest_outcome\": \"PASS\"").count();
    if planted_fail_count != expected_arms {
        return GateRecordStatus::Incomplete(format!(
            "expected {expected_arms} planted_outcome=FAIL entries, found {planted_fail_count}"
        ));
    }
    if honest_pass_count != expected_arms {
        return GateRecordStatus::Incomplete(format!(
            "expected {expected_arms} honest_outcome=PASS entries, found {honest_pass_count}"
        ));
    }
    GateRecordStatus::Pass
}

/// `BD-452.11`: Validates `G-CLM-73` gate-record schema, ADR-073/BD-453/BD-454 citations,
/// conservative-sum fallback, BD-142 D1P-025 ledger-ingestion marker, and stale-revision
/// `PENDING` detection under `INV-WEDGE-04` (verified `execution_input_digest` binding). Checks
/// the live on-disk `docs/delivery/gates/G-CLM-73.md` and `docs/delivery/BD-452/gate_evidence.json`
/// whenever present (mandatory when `FCHEM_BD452_REQUIRE_RECORD=1`).
#[test]
fn bd_452_11_gate_record_schema_and_stale_binding_check() {
    let started = Instant::now();
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root: PathBuf = crate_root
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let live_digest = compute_g_clm_73_execution_input_digest(crate_root);

    let md_path = repo_root.join("docs/delivery/gates/G-CLM-73.md");
    let json_path = repo_root.join("docs/delivery/BD-452/gate_evidence.json");
    let require_on_disk = std::env::var("FCHEM_BD452_REQUIRE_RECORD").as_deref() == Ok("1");

    // Half-present record MUST fail closed.
    assert_eq!(
        md_path.exists(),
        json_path.exists(),
        "half-present G-CLM-73 gate record: md_exists={} json_exists={}",
        md_path.exists(),
        json_path.exists()
    );

    if md_path.exists() || require_on_disk {
        let md_bytes = std::fs::read(&md_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", md_path.display()));
        let json_bytes = std::fs::read(&json_path)
            .unwrap_or_else(|e| panic!("missing {}: {e}", json_path.display()));
        let md_text = String::from_utf8(md_bytes.clone()).expect("UTF-8 G-CLM-73.md");
        let json_text = String::from_utf8(json_bytes.clone()).expect("UTF-8 gate_evidence.json");

        // INV-WEDGE-04: bind live check via verified execution_input_digest + matching 40-hex
        // commit in md & json so later receipt/unrelated commits never stale the record.
        let status = validate_g_clm_73_record(&md_text, &json_text, None, &live_digest);
        assert_eq!(
            status,
            GateRecordStatus::Pass,
            "G-CLM-73 record validation failed (md={}, json={}): {status:?}",
            b3(&md_bytes),
            b3(&json_bytes)
        );

        // Verify on-disk e2e_log_blake3 and every arm's test_file_blake3 match disk.
        let e2e_rel = extract_json_string_field(&json_text, "e2e_log").expect("e2e_log field");
        let e2e_expected =
            extract_json_string_field(&json_text, "e2e_log_blake3").expect("e2e_log_blake3 field");
        let e2e_actual = b3(&std::fs::read(repo_root.join(e2e_rel)).expect("read e2e_log"));
        assert_eq!(
            e2e_actual, e2e_expected,
            "stale e2e_log_blake3 for `{e2e_rel}`: record={e2e_expected} disk={e2e_actual}"
        );
        let mut pos_cursor = 0usize;
        let mut arm_hash_count = 0usize;
        while let Some(pos) = json_text[pos_cursor..].find("\"test\": \"") {
            let slice = &json_text[pos_cursor + pos..];
            let test_rel = extract_json_string_field(slice, "test").expect("arm test path");
            let test_expected =
                extract_json_string_field(slice, "test_file_blake3").expect("arm test_file_blake3");
            let test_actual = b3(&std::fs::read(repo_root.join(test_rel)).expect("read arm test"));
            assert_eq!(
                test_actual, test_expected,
                "stale test_file_blake3 for `{test_rel}`: record={test_expected} disk={test_actual}"
            );
            arm_hash_count += 1;
            pos_cursor += pos + "\"test\": \"".len();
        }
        assert_eq!(arm_hash_count, G_CLM_73_ARMS.len());

        // Stale-binding arm 1: a copy bound to another revision MUST read stale and PENDING!
        let stale_rev = "0000000000000000000000000000000000000000";
        let bound_commit = extract_json_string_field(&json_text, "commit").unwrap();
        let stale_md = md_text.replace(bound_commit, stale_rev);
        let stale_json = json_text.replace(bound_commit, stale_rev);
        let stale_status =
            validate_g_clm_73_record(&stale_md, &stale_json, Some(bound_commit), &live_digest);
        assert!(
            matches!(stale_status, GateRecordStatus::PendingStale(_)),
            "stale copy must report PendingStale, got {stale_status:?}"
        );

        // Stale-binding arm 2: mismatched live execution_input_digest MUST read PendingStale!
        let stale_digest_status = validate_g_clm_73_record(
            &md_text,
            &json_text,
            None,
            "b3:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        );
        assert!(
            matches!(stale_digest_status, GateRecordStatus::PendingStale(_)),
            "mismatched execution_input_digest must report PendingStale, got {stale_digest_status:?}"
        );

        // Missing-clause / corrupted BD-063 schema negative checks MUST fail as Incomplete.
        let missing_adr = md_text.replace("ADR-073", "ADR-000");
        assert!(matches!(
            validate_g_clm_73_record(&missing_adr, &json_text, None, &live_digest),
            GateRecordStatus::Incomplete(_)
        ));
        for bad_json in [
            json_text.replace("\"outcome\": \"PASS\"", "\"outcome\": \"FAIL\""),
            json_text.replacen("\"planted_outcome\": \"FAIL\"", "\"planted_outcome\": \"PASS\"", 1),
            json_text.replacen("\"honest_outcome\": \"PASS\"", "\"honest_outcome\": \"FAIL\"", 1),
            json_text.replace("\"schema\": \"fchem.gate-arm-record.v1\"", "\"schema\": \"wrong\""),
            json_text.replace("\"date\": \"", "\"removed_date\": \""),
            json_text.replace(
                &format!(
                    "\"date\": \"{}\"",
                    extract_json_string_field(&json_text, "date").unwrap()
                ),
                "\"date\": \"2026-02-30\"",
            ),
        ] {
            assert!(
                matches!(
                    validate_g_clm_73_record(&md_text, &bad_json, None, &live_digest),
                    GateRecordStatus::Incomplete(_)
                ),
                "corrupted BD-063 record must fail Incomplete"
            );
        }

        maybe_emit_bd452_log_line(
            &CheckLine {
                bead: "BD-452.11",
                stage: "gate-record".to_owned(),
                inputs: vec![
                    ("gate_md".to_owned(), b3(&md_bytes)),
                    ("gate_json".to_owned(), b3(&json_bytes)),
                    ("execution_inputs".to_owned(), live_digest.clone()),
                ],
                outcome: "PASS",
                refusal: None,
                extra: vec![("arms_verified".to_owned(), "5".to_owned())],
                started,
            }
            .render(),
        );
        maybe_emit_bd452_log_line(
            &CheckLine {
                bead: "BD-452.11",
                stage: "gate-record-stale".to_owned(),
                inputs: vec![
                    ("stale_md".to_owned(), b3(stale_md.as_bytes())),
                    ("stale_json".to_owned(), b3(stale_json.as_bytes())),
                ],
                outcome: "PENDING",
                refusal: None,
                extra: vec![("stale_commit".to_owned(), json_str(stale_rev))],
                started,
            }
            .render(),
        );
    } else {
        // Pre-closeout unit verification of the validator itself (before Commit 2 writes the record).
        let synthetic_rev = "1111111111111111111111111111111111111111";
        let mut md = format!(
            "# G-CLM-73\ncommit: {synthetic_rev}\nexecution_input_digest: {live_digest}\n\
             ADR-073 (BD-453, BD-454)\nPD-173 PD-174\n\
             Fallback: conservative sum over unknown dependence\n\
             ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)\n"
        );
        let mut js = format!(
            "{{\"schema\": \"fchem.gate-arm-record.v1\", \"bead\": \"BD-452\", \
             \"crate\": \"fchem-claim\", \"date\": \"2026-12-11\", \"outcome\": \"PASS\", \
             \"commit\": \"{synthetic_rev}\", \"execution_input_digest\": \"{live_digest}\", \
             \"gates\": ["
        );
        for (_, p, h) in G_CLM_73_ARMS {
            let pf = p.split("::").nth(1).unwrap();
            let hf = h.split("::").nth(1).unwrap();
            md.push_str(&format!("| {pf} | {hf} |\n"));
            js.push_str(&format!(
                "{{\"planted_test\": \"{pf}\", \"planted_outcome\": \"FAIL\", \
                 \"honest_test\": \"{hf}\", \"honest_outcome\": \"PASS\"}},"
            ));
        }
        js.push_str("]}");
        assert_eq!(
            validate_g_clm_73_record(&md, &js, Some(synthetic_rev), &live_digest),
            GateRecordStatus::Pass
        );
        let stale_rev = "2222222222222222222222222222222222222222";
        assert!(matches!(
            validate_g_clm_73_record(
                &md.replace(synthetic_rev, stale_rev),
                &js.replace(synthetic_rev, stale_rev),
                Some(synthetic_rev),
                &live_digest
            ),
            GateRecordStatus::PendingStale(_)
        ));
    }
}
