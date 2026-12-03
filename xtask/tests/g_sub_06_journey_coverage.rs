//! BD-068.02 (G-SUB-06, KILL-WEDGE-10): `xtask check-journey-coverage` planted & honest arms.

use std::collections::BTreeSet;

use xtask::check_journey_coverage::eval::{Rule, evaluate};
use xtask::check_journey_coverage::{
    CrateCoverageInput, JourneyCoverageInput, extract_pub_items_from_sources, parse_receipt,
};
use xtask::loc::records::UtcDate;

fn d(s: &str) -> UtcDate {
    UtcDate::parse(s).unwrap()
}

#[test]
fn g_sub_06_honest_exercised_and_13d_and_exempt_pass() {
    let base_api = extract_pub_items_from_sources(&[(
        "lib.rs".into(),
        "pub fn alpha() {}\npub struct Foo;\n".into(),
    )]);
    let cand_api = extract_pub_items_from_sources(&[(
        "lib.rs".into(),
        "pub fn alpha() {}\npub fn beta() {}\npub struct Foo;\n".into(),
    )]);

    let receipt = parse_receipt(
        "ledger/journeys/J-A-01/r.json",
        r#"{
            "recorded_on": "2026-12-01",
            "crates_exercised": ["fchem-formulation"],
            "crates_linked": ["fchem-formulation", "fchem-polymer", "fchem-vv"],
            "stages": [{
                "name": "s1",
                "produced": [{"key": "x", "kind": "scalar", "value": "1"}],
                "consumed": [{"crate": "fchem-formulation", "into": "quantity", "operation": "op", "target": "x"}]
            }]
        }"#,
        d("2026-12-01"),
    )
    .unwrap();

    let v = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-13"),
        receipts: vec![receipt],
        crates: vec![
            // Genuinely exercised on 2026-12-01 (12d ago) -> un-frozen, can add pub fn beta.
            CrateCoverageInput {
                name: "fchem-formulation".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-01"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: cand_api.clone(),
                positive_loc_non_test_change: true,
                has_recorded_debt_fix: false,
            },
            // Never exercised yet, but only 13 days old -> not yet frozen at day 13!
            CrateCoverageInput {
                name: "fchem-polymer".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-30"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: cand_api.clone(),
                positive_loc_non_test_change: true,
                has_recorded_debt_fix: false,
            },
            // Exempt tool/test crate (`fchem-vv`) -> never frozen.
            CrateCoverageInput {
                name: "fchem-vv".into(),
                exempt_14d_freeze: true,
                created_on: d("2026-10-01"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: cand_api.clone(),
                positive_loc_non_test_change: true,
                has_recorded_debt_fix: false,
            },
            // Frozen (>=14d unexercised), test fix / net-LOC <= 0 refactor with NO new pub item -> allowed without DEBT-nnn!
            CrateCoverageInput {
                name: "fchem-elements".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-20"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: base_api.clone(),
                positive_loc_non_test_change: false,
                has_recorded_debt_fix: false,
            },
            // Frozen (>=14d unexercised), positive non-test LOC fix WITH recorded DEBT-nnn & NO new pub item -> allowed!
            CrateCoverageInput {
                name: "fchem-formula".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-20"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: base_api,
                positive_loc_non_test_change: true,
                has_recorded_debt_fix: true,
            },
        ],
    });
    assert!(v.is_ok(), "unexpected findings: {:?}", v.findings);
    assert!(v.exercised_crates.contains("fchem-formulation"));
    assert!(v.frozen_crates.contains("fchem-elements"));
    assert!(v.frozen_crates.contains("fchem-formula"));
    assert!(!v.frozen_crates.contains("fchem-polymer"));
    assert!(!v.frozen_crates.contains("fchem-vv"));
    let rec_form = v
        .records
        .iter()
        .find(|r| r.crate_name == "fchem-formulation")
        .unwrap();
    assert_eq!(rec_form.test_disposition, "CriterionMet");
    assert_eq!(rec_form.scientific_conclusion, "Inconclusive");
    assert_eq!(rec_form.portfolio_action, "Continue");
    let rec_elem = v
        .records
        .iter()
        .find(|r| r.crate_name == "fchem-elements")
        .unwrap();
    assert_eq!(rec_elem.test_disposition, "CriterionNotMet");
    assert_eq!(rec_elem.scientific_conclusion, "Inconclusive");
    assert_eq!(rec_elem.portfolio_action, "Shelve");
    assert!(rec_elem.reentry_criterion.is_some());
}

#[test]
fn g_sub_06_planted_14d_linked_only_and_noop_freeze_fail_with_rule7() {
    let base_api =
        extract_pub_items_from_sources(&[("lib.rs".into(), "pub fn old_fn() {}\n".into())]);
    let cand_widened = extract_pub_items_from_sources(&[(
        "lib.rs".into(),
        "/* pub fn commented_out() {} */\npub fn old_fn() {}\npub fn new_fn() {}\npub use inner::Leaked;\n#[macro_export]\nmacro_rules! exported_mac { () => {}; }\n".into(),
    )]);
    assert!(cand_widened.contains("macro_export::exported_mac"));
    assert!(!cand_widened.iter().any(|i| i.contains("commented_out")));

    // Receipt has:
    // - `fchem-polymer` ONLY in `crates_linked` (never exercised)
    // - `fchem-molgraph` listed in `crates_exercised` ONLY via a no-op call (`into: "noop"`, empty `produced`)
    let receipt = parse_receipt(
        "ledger/journeys/J-A-01/r.json",
        r#"{
            "recorded_on": "2026-12-01",
            "crates_exercised": ["fchem-molgraph"],
            "crates_linked": ["fchem-polymer", "fchem-molgraph"],
            "stages": [{
                "name": "noop_stage",
                "produced": [],
                "consumed": [{"crate": "fchem-molgraph", "into": "noop", "operation": "span_only", "target": "none"}]
            }]
        }"#,
        d("2026-12-01"),
    )
    .unwrap();

    let v = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-14"),
        receipts: vec![receipt],
        crates: vec![
            // DEBT-nnn still cannot permit new public items on a frozen crate (§44.4/ADR-118).
            CrateCoverageInput {
                name: "fchem-polymer".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-30"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: cand_widened.clone(),
                positive_loc_non_test_change: false,
                has_recorded_debt_fix: true,
            },
            CrateCoverageInput {
                name: "fchem-molgraph".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-30"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: cand_widened,
                positive_loc_non_test_change: false,
                has_recorded_debt_fix: false,
            },
            // Frozen crate with positive non-test LOC edit WITHOUT DEBT-nnn must also fail.
            CrateCoverageInput {
                name: "fchem-specimen".into(),
                exempt_14d_freeze: false,
                created_on: d("2026-11-30"),
                base_pub_items: base_api.clone(),
                candidate_pub_items: base_api,
                positive_loc_non_test_change: true,
                has_recorded_debt_fix: false,
            },
        ],
    });
    assert_eq!(v.findings.len(), 3, "{:?}", v.findings);
    let frozen: BTreeSet<&str> = v.findings.iter().map(|f| f.crate_name.as_str()).collect();
    assert!(frozen.contains("fchem-polymer"));
    assert!(frozen.contains("fchem-molgraph"));
    assert!(frozen.contains("fchem-specimen"));
    for f in &v.findings {
        assert_eq!(f.rule, Rule::KillWedge10);
        assert_eq!(f.test_disposition, "CriterionNotMet");
        assert_eq!(f.scientific_conclusion, "Inconclusive");
        assert_eq!(f.portfolio_action, "Shelve");
        assert!(!f.reentry_criterion.is_empty());
    }
}
