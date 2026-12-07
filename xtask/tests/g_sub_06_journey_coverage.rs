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

/// BD-068.03: Explicit G-SUB-06 / KILL-WEDGE-10 planted & honest arms:
/// (1) absent 14 days freezes, (2) linked-never-called freezes, (3) span-only no-op freezes,
/// (4) genuinely consumed crate passes; emits valid §56.0 non-journey JSON line.
#[test]
fn bd_068_03_planted_three_cases_freeze_and_honest_consumed_passes() {
    let started = std::time::Instant::now();
    let receipt_raw = r#"{
        "recorded_on": "2026-12-10",
        "crates_linked": ["crate-linked-only", "crate-span-noop", "crate-consumed"],
        "crates_exercised": ["crate-span-noop", "crate-consumed"],
        "stages": [
            {
                "id": "s1",
                "produced": ["w_pcm"],
                "consumed": [
                    {"crate": "crate-span-noop", "into": "span"},
                    {"crate": "crate-consumed", "into": "quantity"}
                ]
            },
            {
                "id": "s2-empty-noop",
                "produced": [],
                "consumed": [{"crate": "crate-span-noop", "into": "quantity"}]
            }
        ]
    }"#;
    let receipt = parse_receipt("ledger/journeys/J-A-01/bd068_03.json", receipt_raw, d("2026-12-10")).unwrap();
    let base_api = extract_pub_items_from_sources(&[("lib.rs".into(), "pub fn a() {}\n".into())]);
    let mk = |name: &str| CrateCoverageInput {
        name: name.to_owned(),
        exempt_14d_freeze: false,
        created_on: d("2026-11-20"),
        base_pub_items: base_api.clone(),
        candidate_pub_items: base_api.clone(),
        positive_loc_non_test_change: false,
        has_recorded_debt_fix: false,
    };
    let verdict = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-14"),
        receipts: vec![receipt],
        crates: vec![
            mk("crate-absent-14d"),
            mk("crate-linked-only"),
            mk("crate-span-noop"),
            mk("crate-consumed"),
        ],
    });
    let frozen: BTreeSet<&str> = verdict
        .records
        .iter()
        .filter(|r| r.frozen)
        .map(|r| r.crate_name.as_str())
        .collect();
    assert!(frozen.contains("crate-absent-14d"), "absent 14d must freeze");
    assert!(frozen.contains("crate-linked-only"), "linked-only must freeze");
    assert!(frozen.contains("crate-span-noop"), "span-only no-op must freeze");
    assert!(!frozen.contains("crate-consumed"), "genuinely consumed crate must pass");

    let line = xtask::journey::run_log::RunLine::check("BD-068.03", "g-sub-06/arms", started)
        .input("receipt", xtask::journey::b3::digest(receipt_raw.as_bytes()))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log line");
    assert!(line.contains("\"bead\":\"BD-068.03\""));
}

/// BD-068.04: 1,000-case seeded receipt-history property over `evaluate`:
/// 1. Adding spans or `crates_linked` entries to any receipt NEVER changes the frozen set.
/// 2. Removing a genuine consumption from any receipt can ONLY grow the frozen set.
/// 3. Advancing `eval_date` forward can ONLY grow the frozen set.
#[test]
fn bd_068_04_property_1000_seeded_receipt_histories() {
    const CASES: usize = 1_000;
    const SEED: u64 = 0x0068_0004_1000;
    let started = std::time::Instant::now();
    let mut state = SEED;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let crate_names = ["c-alpha", "c-beta", "c-gamma", "c-delta", "c-epsilon", "c-zeta"];
    let base_day = d("2026-11-01").days_since_epoch();
    let base_api = BTreeSet::from(["fn a".to_owned()]);

    let frozen_set = |eval_date: UtcDate, receipts: Vec<xtask::check_journey_coverage::ReceiptCoverage>, crates: &[CrateCoverageInput]| -> BTreeSet<String> {
        evaluate(&JourneyCoverageInput {
            eval_date,
            crates: crates.to_vec(),
            receipts,
        })
        .records
        .into_iter()
        .filter(|r| r.frozen)
        .map(|r| r.crate_name)
        .collect()
    };

    for case in 0..CASES {
        let eval_offset = 15 + (next_u64() % 30) as i64;
        let eval_date = UtcDate::from_days_since_epoch(base_day + eval_offset);
        let crates: Vec<CrateCoverageInput> = crate_names
            .iter()
            .map(|&name| {
                let created_off = (next_u64() % 25) as i64;
                CrateCoverageInput {
                    name: name.to_owned(),
                    exempt_14d_freeze: (next_u64() % 11) == 0,
                    created_on: UtcDate::from_days_since_epoch(base_day + created_off),
                    base_pub_items: base_api.clone(),
                    candidate_pub_items: base_api.clone(),
                    positive_loc_non_test_change: false,
                    has_recorded_debt_fix: false,
                }
            })
            .collect();

        let n_rec = 1 + (next_u64() as usize % 6);
        let mut base_receipts = Vec::with_capacity(n_rec);
        let mut noisy_receipts = Vec::with_capacity(n_rec);
        let mut thinned_receipts = Vec::with_capacity(n_rec);

        for ri in 0..n_rec {
            let rec_day = UtcDate::from_days_since_epoch(
                base_day + (next_u64() % (eval_offset as u64 + 1)) as i64,
            );
            let mut linked = Vec::new();
            let mut exercised = Vec::new();
            let mut consumed = Vec::new();
            let mut noisy_linked = Vec::new();
            let mut noisy_exercised = Vec::new();
            let mut noisy_consumed = Vec::new();
            let mut thin_consumed = Vec::new();

            for &cn in &crate_names {
                let bits = next_u64();
                let is_genuine = (bits & 3) == 0;
                let is_link = (bits & 4) != 0;
                if is_link {
                    linked.push(format!("\"{cn}\""));
                }
                noisy_linked.push(format!("\"{cn}\""));
                if is_genuine {
                    exercised.push(format!("\"{cn}\""));
                    noisy_exercised.push(format!("\"{cn}\""));
                    let kind = if (bits & 8) == 0 { "quantity" } else { "refusal" };
                    let row = format!("{{\"crate\":\"{cn}\",\"into\":\"{kind}\"}}");
                    consumed.push(row.clone());
                    noisy_consumed.push(row.clone());
                    if (bits & 16) == 0 {
                        thin_consumed.push(row);
                    }
                } else {
                    // Add span-only no-op for non-genuine crates in noisy receipt!
                    noisy_exercised.push(format!("\"{cn}\""));
                    noisy_consumed.push(format!("{{\"crate\":\"{cn}\",\"into\":\"span\"}}"));
                }
            }
            let mk_json = |l: &[String], e: &[String], c: &[String]| {
                format!(
                    "{{\"recorded_on\":\"{rec_day}\",\"crates_linked\":[{}],\"crates_exercised\":[{}],\"stages\":[{{\"id\":\"s\",\"produced\":[\"q\"],\"consumed\":[{}]}}]}}",
                    l.join(","),
                    e.join(","),
                    c.join(",")
                )
            };
            let lbl = format!("r_{case}_{ri}.json");
            base_receipts.push(parse_receipt(&lbl, &mk_json(&linked, &exercised, &consumed), rec_day).unwrap());
            noisy_receipts.push(parse_receipt(&lbl, &mk_json(&noisy_linked, &noisy_exercised, &noisy_consumed), rec_day).unwrap());
            thinned_receipts.push(parse_receipt(&lbl, &mk_json(&linked, &exercised, &thin_consumed), rec_day).unwrap());
        }

        let f_base = frozen_set(eval_date, base_receipts.clone(), &crates);
        let f_noisy = frozen_set(eval_date, noisy_receipts, &crates);
        assert_eq!(
            f_base, f_noisy,
            "seed={SEED:#x} case={case}: adding links or span-only no-ops changed frozen set!"
        );

        let f_thin = frozen_set(eval_date, thinned_receipts, &crates);
        assert!(
            f_base.is_subset(&f_thin),
            "seed={SEED:#x} case={case}: removing a genuine consumption SHRANK frozen set! base={f_base:?} thin={f_thin:?}"
        );

        let later = UtcDate::from_days_since_epoch(
            eval_date.days_since_epoch() + 1 + (next_u64() % 20) as i64,
        );
        let f_later = frozen_set(later, base_receipts, &crates);
        assert!(
            f_base.is_subset(&f_later),
            "seed={SEED:#x} case={case}: advancing eval_date SHRANK frozen set!"
        );
    }

    let seed_digest = xtask::journey::b3::digest(&SEED.to_le_bytes());
    let line = xtask::journey::run_log::RunLine::check("BD-068.04", "g-sub-06/property-1000", started)
        .input("seed_0x6800041000", seed_digest)
        .extra("cases", CASES.to_string())
        .extra("seed", format!("\"{SEED:#x}\""))
        .outcome("PASS")
        .render()
        .expect("valid §56.0 log line");
    assert!(line.contains("\"bead\":\"BD-068.04\"") && line.contains("\"cases\":1000"));
}
