//! BD-126.04: G-ID-03 gate arm — durability card missing `recovery_time` (planted) refuses
//! `FCHEM-DATA-AXES-MISSING`; complete durability card (honest) passes (CGR-06; §8.7; §48.2).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::durability_axes::lint_durability_text;
use std::time::Instant;
use support::{Line, b3, emit, workspace};

const PLANTED_MISSING_RECOVERY_TIME: &str = "\
card_id = \"g-id-03-planted-missing-recovery-time\"\n\
property = \"compression_set_iso7214\"\n\
skin_oil_exposure = \"synthetic_sebum_24h\"\n\
sebum_condition_known = [0, 0]\n\
counterface_class = \"stainless_steel_ra04\"\n\
radiant_dose_known = \"dark\"\n\
oxygen_availability = \"air\"\n\
cleaner_exposure_known = \"no-cleaner\"\n";

const HONEST_COMPLETE_DURABILITY: &str = "\
card_id = \"g-id-03-honest-plastazote-ld33\"\n\
property = \"compression_set_iso7214\"\n\
skin_oil_exposure = \"synthetic_sebum_24h\"\n\
sebum_condition_known = [0, 0]\n\
recovery_time = 1800\n\
counterface_class = \"stainless_steel_ra04\"\n\
radiant_dose_known = \"dark\"\n\
oxygen_availability = \"air\"\n\
cleaner_exposure_known = \"no-cleaner\"\n";

#[test]
fn g_id_03_planted_missing_recovery_time_refuses() {
    let started = Instant::now();
    let res = lint_durability_text(PLANTED_MISSING_RECOVERY_TIME);
    let err = match res {
        Ok(()) => panic!(
            "planted defect not detected (CGR-06): expected FCHEM-DATA-AXES-MISSING on card:\n{PLANTED_MISSING_RECOVERY_TIME}"
        ),
        Err(e) => e,
    };
    assert_eq!(
        err.rule, Rule::AxesMissing,
        "expected AxesMissing, got {err} on card:\n{PLANTED_MISSING_RECOVERY_TIME}"
    );
    assert_eq!(err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert!(
        err.reason.contains("recovery_time"),
        "expected refusal to name recovery_time, got: {}",
        err.reason
    );
    let line = Line::check("BD-126.04", "g-id-03/planted-missing-recovery-time", started)
        .input("card", b3(PLANTED_MISSING_RECOVERY_TIME.as_bytes()))
        .refused(&err)
        .render();
    emit("bd126_04_g_id_03_planted.jsonl", &[line]);
}

#[test]
fn g_id_03_honest_complete_durability_card_passes() {
    let started = Instant::now();
    lint_durability_text(HONEST_COMPLETE_DURABILITY).unwrap_or_else(|e| {
        panic!("expected PASS on honest card, got {e}\ncard:\n{HONEST_COMPLETE_DURABILITY}")
    });
    let line = Line::check("BD-126.04", "g-id-03/honest-complete-card", started)
        .input("card", b3(HONEST_COMPLETE_DURABILITY.as_bytes()))
        .render();
    emit("bd126_04_g_id_03_honest.jsonl", &[line]);
}

#[test]
fn g_id_03_contract_entry_names_existing_tests() {
    let contract = std::fs::read_to_string(workspace().join("crates/fchem-packs/CONTRACT.md"))
        .expect("read CONTRACT.md");
    let row = contract
        .lines()
        .find(|l| l.starts_with("| G-ID-03 (BD-126.04) |"))
        .expect("CONTRACT.md missing G-ID-03 (BD-126.04) conformance row");
    assert!(row.contains("recovery_time"), "row must name planted card: {row}");
    let src = include_str!("g_id_03.rs");
    for test_fn in [
        "g_id_03_planted_missing_recovery_time_refuses",
        "g_id_03_honest_complete_durability_card_passes",
    ] {
        assert!(row.contains(&format!("`tests/g_id_03.rs::{test_fn}`")), "missing {test_fn} in {row}");
        assert!(src.contains(&format!("fn {test_fn}()")), "missing fn {test_fn}");
        assert!(
            !src.contains(&format!("#[ignore]\nfn {test_fn}()")),
            "{test_fn} must not be ignored"
        );
    }
}
