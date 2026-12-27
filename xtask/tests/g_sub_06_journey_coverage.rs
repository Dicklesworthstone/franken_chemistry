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
fn coverage_does_not_borrow_exercise_from_tomorrow() {
    let older = parse_receipt(
        "older.json",
        r#"{
            "crates_exercised": ["foam"],
            "stages": [{
                "produced": [{"key":"mass"}],
                "consumed": [{"crate":"foam","into":"quantity","operation":"weigh","target":"mass"}]
            }]
        }"#,
        d("2026-12-01"),
    )
    .unwrap();
    let mut tomorrow = older.clone();
    tomorrow.recorded_on = d("2026-12-16");
    tomorrow.crates_linked.insert("later-link".into());
    let mut input = JourneyCoverageInput {
        eval_date: d("2026-12-14"),
        crates: vec![CrateCoverageInput {
            name: "foam".into(),
            exempt_14d_freeze: false,
            created_on: d("2026-11-01"),
            base_pub_items: BTreeSet::new(),
            candidate_pub_items: BTreeSet::from(["fn new_item".into()]),
            positive_loc_non_test_change: true,
            has_recorded_debt_fix: false,
        }],
        receipts: vec![tomorrow, older],
    };
    let before = evaluate(&input);
    assert!(before.is_ok());
    assert_eq!(before.approaching_freeze[0].days_remaining, 1);

    input.eval_date = d("2026-12-15");
    let stale = evaluate(&input);
    assert!(!stale.is_ok());
    assert_eq!(stale.records[0].absent_days, 14);
    assert!(stale.frozen_crates.contains("foam"));
    assert!(stale.linked_only_crates.is_empty());

    input.receipts.truncate(1);
    let future_only = evaluate(&input);
    assert!(future_only.exercised_crates.is_empty());
    assert!(future_only.frozen_crates.contains("foam"));

    input.eval_date = d("2026-12-16");
    let fresh = evaluate(&input);
    assert!(fresh.is_ok());
    assert_eq!(fresh.records[0].absent_days, 0);
    assert!(fresh.exercised_crates.contains("foam"));
    assert!(fresh.linked_only_crates.contains("later-link"));

    input.eval_date = d("2026-10-31");
    assert_eq!(evaluate(&input).records[0].absent_days, 0);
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

#[test]
fn only_targets_recorded_by_the_consuming_stage_count() {
    let raw = r#"{
        "crates_exercised": ["mass","wrong-key","wrong-stage","unnamed","denied","wrong-code","missing"],
        "stages": [
            {
                "outcome":{"kind":"Evaluated"},
                "produced":[{"key":"mass_g"}],
                "consumed":[
                    {"crate":"mass","operation":"weigh","into":"quantity","target":"mass_g"},
                    {"crate":"wrong-key","operation":"weigh","into":"quantity","target":"volume"},
                    {"crate":"wrong-stage","operation":"check","into":"refusal","target":"FCHEM-DATA-RIGHTS-PURPOSE"},
                    {"crate":"unnamed","operation":" ","into":"quantity","target":"mass_g"}
                ]
            },
            {
                "outcome":{"kind":"Refused","code":"FCHEM-DATA-RIGHTS-PURPOSE"},
                "produced":[],
                "consumed":[
                    {"crate":"denied","operation":"audit","into":"refusal","target":"FCHEM-DATA-RIGHTS-PURPOSE"},
                    {"crate":"wrong-code","operation":"audit","into":"refusal","target":"FCHEM-DUR-SERVICE-LIFE"},
                    {"crate":"missing","operation":"weigh","into":"quantity","target":"mass_g"}
                ]
            }
        ]
    }"#;
    let exercised = |text: &str| {
        parse_receipt("targets.json", text, d("2026-12-19"))
            .unwrap()
            .genuinely_exercised
    };
    let expected = BTreeSet::from(["mass".to_owned(), "denied".to_owned()]);
    assert_eq!(exercised(raw), expected);
    // A refusal does not erase a different quantity the same stage really produced.
    let mixed = raw.replace(r#""produced":[]"#, r#""produced":[{"key":"mass_g"}]"#);
    let mut with_quantity = expected;
    with_quantity.insert("missing".to_owned());
    assert_eq!(exercised(&mixed), with_quantity);
    assert!(exercised(r#"{"crates_exercised":["mass"]}"#).is_empty());
    assert!(exercised(r#"{"crates_exercised":["mass"],"stages":true}"#).is_empty());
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
                "produced": [{"key":"w_pcm"}],
                "consumed": [
                    {"crate": "crate-span-noop", "into": "span"},
                    {"crate":"crate-consumed","into":"quantity","operation":"weigh","target":"w_pcm"}
                ]
            },
            {
                "id": "s2-empty-noop",
                "produced": [],
                "consumed": [{"crate": "crate-span-noop", "into": "quantity"}]
            }
        ]
    }"#;
    let receipt = parse_receipt(
        "ledger/journeys/J-A-01/bd068_03.json",
        receipt_raw,
        d("2026-12-10"),
    )
    .unwrap();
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
    assert!(
        frozen.contains("crate-absent-14d"),
        "absent 14d must freeze"
    );
    assert!(
        frozen.contains("crate-linked-only"),
        "linked-only must freeze"
    );
    assert!(
        frozen.contains("crate-span-noop"),
        "span-only no-op must freeze"
    );
    assert!(
        !frozen.contains("crate-consumed"),
        "genuinely consumed crate must pass"
    );

    let line = xtask::journey::run_log::RunLine::check("BD-068.03", "g-sub-06/arms", started)
        .input(
            "receipt",
            xtask::journey::b3::digest(receipt_raw.as_bytes()),
        )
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
    let crate_names = [
        "c-alpha",
        "c-beta",
        "c-gamma",
        "c-delta",
        "c-epsilon",
        "c-zeta",
    ];
    let base_day = d("2026-11-01").days_since_epoch();
    let base_api = BTreeSet::from(["fn a".to_owned()]);

    let frozen_set = |eval_date: UtcDate,
                      receipts: Vec<xtask::check_journey_coverage::ReceiptCoverage>,
                      crates: &[CrateCoverageInput]|
     -> BTreeSet<String> {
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
                    let (kind, target) = if (bits & 8) == 0 {
                        ("quantity", "q")
                    } else {
                        ("refusal", "FCHEM-DATA-RIGHTS-PURPOSE")
                    };
                    let row = format!(
                        r#"{{"crate":"{cn}","into":"{kind}","operation":"read","target":"{target}"}}"#
                    );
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
                    r#"{{"recorded_on":"{rec_day}","crates_linked":[{}],"crates_exercised":[{}],
                        "stages":[{{"id":"s","produced":[{{"key":"q"}}],
                            "outcome":{{"kind":"Refused","code":"FCHEM-DATA-RIGHTS-PURPOSE"}},
                            "consumed":[{}]}}]}}"#,
                    l.join(","),
                    e.join(","),
                    c.join(",")
                )
            };
            let lbl = format!("r_{case}_{ri}.json");
            base_receipts.push(
                parse_receipt(&lbl, &mk_json(&linked, &exercised, &consumed), rec_day).unwrap(),
            );
            noisy_receipts.push(
                parse_receipt(
                    &lbl,
                    &mk_json(&noisy_linked, &noisy_exercised, &noisy_consumed),
                    rec_day,
                )
                .unwrap(),
            );
            thinned_receipts.push(
                parse_receipt(&lbl, &mk_json(&linked, &exercised, &thin_consumed), rec_day)
                    .unwrap(),
            );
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
    let line =
        xtask::journey::run_log::RunLine::check("BD-068.04", "g-sub-06/property-1000", started)
            .input("seed_0x6800041000", seed_digest)
            .extra("cases", CASES.to_string())
            .extra("seed", format!("\"{SEED:#x}\""))
            .outcome("PASS")
            .render()
            .expect("valid §56.0 log line");
    assert!(line.contains("\"bead\":\"BD-068.04\"") && line.contains("\"cases\":1000"));
}

fn exercised_receipt(crates: &[&str], day: Option<&str>) -> String {
    let date = day
        .map(|d| format!(r#""recorded_on":"{d}","#))
        .unwrap_or_default();
    let names = crates
        .iter()
        .map(|c| format!(r#""{c}""#))
        .collect::<Vec<_>>()
        .join(",");
    let consumed = crates
        .iter()
        .map(|c| {
            format!(r#"{{"crate":"{c}","operation":"weigh","into":"quantity","target":"mass"}}"#)
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"{{{date}"crates_exercised":[{names}],"crates_linked":[{names}],"stages":[{{
            "produced":[{{"key":"mass"}}],"consumed":[{consumed}]
        }}]}}"#
    )
}

fn git_at(dir: &std::path::Path, date: &str, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_AUTHOR_NAME", "xtask-test")
        .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
        .env("GIT_COMMITTER_NAME", "xtask-test")
        .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
        .env("GIT_AUTHOR_DATE", format!("{date}T12:00:00Z"))
        .env("GIT_COMMITTER_DATE", format!("{date}T12:00:00Z"))
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Removes its directory when the test ends: a repository left under the target directory keeps rch from using that
/// worker again.
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    Scratch(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("{name}-{}", std::process::id())),
    )
}

/// Runs the built binary: on the merge lane `GIT_DIR` names the lane's own snapshot, and a call inside this process
/// would read that instead of `root`.
fn coverage(root: &std::path::Path, extra: &[&str], fail_on_frozen: bool) -> (i32, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .arg("check-journey-coverage")
        .arg("--repo-root")
        .arg(root)
        .args(extra)
        .args(fail_on_frozen.then_some("--fail-on-frozen"))
        .output()
        .expect("run xtask");
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), text)
}

/// BD-027.35: an untouched crate frozen for 14 days is reported, and fails only under `--fail-on-frozen`. The run is of 2026-12-01, its receipt is
/// committed two days later, the manifest is edited on 2026-12-12 and every modification time is today, so any date but
/// the run's own would hide the freeze.
#[test]
fn bd_027_35_cli_fail_on_frozen_dates_a_receipt_by_its_run() {
    let dir = scratch("g-sub-06-frozen");
    let repo = dir.0.join("repo");
    let write = |rel: &str, text: &str| {
        let p = repo.join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    };
    let ws = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let budget = std::fs::read_to_string(ws.join("registries/loc_budget.toml")).expect("budget");
    write("registries/loc_budget.toml", &budget);
    let manifest = "[package]\nname = \"fchem-elements\"\nversion = \"0.0.0\"\n";
    write("crates/fchem-elements/Cargo.toml", manifest);
    write("crates/fchem-elements/src/lib.rs", "pub fn a() {}\n");
    git_at(&repo, "2026-11-20", &["init", "-q"]);
    git_at(&repo, "2026-11-20", &["add", "-A"]);
    git_at(&repo, "2026-11-20", &["commit", "-q", "-m", "crate"]);
    write(
        "ledger/journeys/J-A-01/r.json",
        &exercised_receipt(&["fchem-elements"], None),
    );
    write(
        "ledger/journeys/J-A-01/r.jsonl",
        "{\"ts\":\"2026-11-30T23:59:59Z\"}\n{\"ts\":\"2026-12-01T00:00:01Z\"}\n",
    );
    git_at(&repo, "2026-12-03", &["add", "-A"]);
    git_at(&repo, "2026-12-03", &["commit", "-q", "-m", "receipt"]);
    write(
        "crates/fchem-elements/Cargo.toml",
        &format!("{manifest}edition = \"2024\"\n"),
    );
    git_at(&repo, "2026-12-12", &["commit", "-q", "-a", "-m", "edit"]);

    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-14"], true);
    assert_eq!(code, 0, "day 13 is inside the window\n{text}");
    assert!(text.contains("PASS") && text.contains("0 frozen"), "{text}");

    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-15"], true);
    assert_eq!(code, 1, "day 14 is frozen\n{text}");
    assert!(text.contains("FAIL") && text.contains("1 frozen"), "{text}");
    assert!(
        text.contains("[kill-wedge-10/crate-frozen] fchem-elements: 14 days"),
        "{text}"
    );

    // Without the flag the §44.4 merge semantics hold: an untouched frozen crate is reported and passes, a new public
    // item in it fails.
    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-15"], false);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("PASS") && text.contains("1 frozen"), "{text}");
    write(
        "crates/fchem-elements/src/lib.rs",
        "pub fn a() {}\npub fn b() {}\n",
    );
    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-15"], false);
    assert_eq!(code, 1, "a new public item on a frozen crate\n{text}");
    assert!(text.contains("added 1 public item(s)"), "{text}");
    write("crates/fchem-elements/src/lib.rs", "pub fn a() {}\n");

    // A receipt without a run log lifts the freeze before it is committed (dated today) and after (dated by its commit).
    write(
        "ledger/journeys/J-A-01/r2.json",
        &exercised_receipt(&["fchem-elements"], None),
    );
    let (code, text) = coverage(&repo, &[], true);
    assert_eq!(code, 0, "an uncommitted receipt of today\n{text}");
    git_at(&repo, "2026-12-15", &["add", "-A"]);
    git_at(&repo, "2026-12-15", &["commit", "-q", "-m", "receipt 2"]);
    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-28"], true);
    assert_eq!(code, 0, "{text}");
    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-29"], true);
    assert_eq!(code, 1, "{text}");

    // A run log that cannot date its run is an error, not a fallback to a later date.
    write("ledger/journeys/J-A-01/r2.jsonl", "{\"stage\":\"s1\"}\n");
    let (code, text) = coverage(&repo, &["--eval-date", "2026-12-28"], true);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("r2.jsonl"), "{text}");

    // In a shallow clone every file seems to have been added by the boundary commit.
    let url = format!("file://{}", repo.display());
    git_at(
        &dir.0,
        "2026-12-15",
        &["clone", "-q", "--depth", "1", &url, "shallow"],
    );
    let (code, text) = coverage(&dir.0.join("shallow"), &["--eval-date", "2026-12-29"], true);
    assert_eq!(code, 2, "a shallow clone cannot be judged\n{text}");
    assert!(text.contains("shallow clone"), "{text}");
}

/// BD-027.36: five crates whose last run is 15 days old. Untouched they pass, a public item added to one of them fails
/// and names it, `--fail-on-frozen` names all five, and one new run lifts the freeze from the crates it exercises only.
#[test]
fn bd_027_36_fail_on_frozen_names_every_stale_crate() {
    const FIVE: [&str; 5] = [
        "fchem-elements",
        "fchem-formulation",
        "fchem-molgraph",
        "fchem-packs",
        "fchem-polymer",
    ];
    let dir = scratch("g-sub-06-five");
    let repo = dir.0.join("repo");
    let write = |rel: &str, text: &str| {
        let p = repo.join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    };
    let receipt = |crates: &[&str]| exercised_receipt(crates, Some("DATE"));
    let ws = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let budget = std::fs::read_to_string(ws.join("registries/loc_budget.toml")).expect("budget");
    write("registries/loc_budget.toml", &budget);
    for c in FIVE {
        write(
            &format!("crates/{c}/Cargo.toml"),
            &format!("[package]\nname = \"{c}\"\nversion = \"0.0.0\"\n"),
        );
        write(&format!("crates/{c}/src/lib.rs"), "pub fn a() {}\n");
    }
    write(
        "ledger/journeys/J-B-01/old.json",
        &receipt(&FIVE).replace("DATE", "2026-12-04"),
    );
    git_at(&repo, "2026-11-30", &["init", "-q"]);
    git_at(&repo, "2026-11-30", &["add", "-A"]);
    git_at(&repo, "2026-11-30", &["commit", "-q", "-m", "five crates"]);
    let day15 = ["--eval-date", "2026-12-19"];
    let named = |text: &str| {
        FIVE.into_iter()
            .filter(|c| text.contains(&format!("[kill-wedge-10/crate-frozen] {c}: 15 days")))
            .collect::<Vec<_>>()
    };

    let (code, text) = coverage(&repo, &day15, false);
    assert_eq!(code, 0, "untouched\n{text}");
    assert!(text.contains("5 frozen, 0 finding(s)"), "{text}");
    let (code, text) = coverage(&repo, &day15, true);
    assert_eq!(code, 1, "{text}");
    assert_eq!(named(&text), FIVE, "{text}");

    write(
        "crates/fchem-molgraph/src/lib.rs",
        "pub fn a() {}\npub fn b() {}\n",
    );
    let (code, text) = coverage(&repo, &day15, false);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("KILL-WEDGE-10: `fchem-molgraph` frozen") && !text.contains("`fchem-packs`"),
        "{text}"
    );
    write("crates/fchem-molgraph/src/lib.rs", "pub fn a() {}\n");

    write(
        "ledger/journeys/J-B-01/new.json",
        &receipt(&FIVE[..4]).replace("DATE", "2026-12-19"),
    );
    let (code, text) = coverage(&repo, &day15, true);
    assert_eq!(code, 1, "{text}");
    assert_eq!(named(&text), ["fchem-polymer"], "{text}");
    write(
        "ledger/journeys/J-B-02/new.json",
        &receipt(&FIVE[4..]).replace("DATE", "2026-12-19"),
    );
    let (code, text) = coverage(&repo, &day15, true);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("0 frozen"), "{text}");
}

/// BD-027.36 honest arm: evaluate the real `ledger/journeys/` receipts on disk at 2026-12-19 using
/// each receipt's companion `.jsonl` run date (`ts`), proving all 5 previously frozen crates are
/// genuinely exercised and `frozen_crates` is empty (`0 frozen`) across all 13 M0 crates.
#[test]
fn bd_027_36_fresh_ledger_receipts_unfreeze_all_exercised_m0_crates() {
    let ws = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let ledger = ws.join("ledger/journeys");
    let mut receipts = Vec::new();
    for jid in ["J-A-01", "J-B-01", "J-B-02"] {
        let dir = ledger.join(jid);
        for entry in std::fs::read_dir(&dir).expect("read journey ledger dir") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = std::fs::read_to_string(&path).expect("read receipt");
            let log_path = path.with_extension("jsonl");
            let fallback = if log_path.is_file() {
                let log_text = std::fs::read_to_string(&log_path).expect("read log");
                log_text
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .filter_map(|l| {
                        let (_, rest) = l.split_once("\"ts\":\"")?;
                        rest.get(..10).and_then(|s| UtcDate::parse(s).ok())
                    })
                    .max()
                    .expect("log must have ts")
            } else {
                // The one historical baseline without a companion log first appeared in 0a67f6c2.
                assert!(path.ends_with("J-B-02/baseline.json"), "missing log for {path:?}");
                d("2026-12-03")
            };
            let rel = path.strip_prefix(&ws).unwrap_or(&path).to_string_lossy();
            receipts.push(parse_receipt(&rel, &raw, fallback).expect("parse receipt"));
        }
    }
    assert!(
        receipts.iter().any(|r| r.recorded_on == d("2026-12-19")),
        "expected fresh 2026-12-19 receipts in ledger/journeys/"
    );

    let base_api = extract_pub_items_from_sources(&[("lib.rs".into(), "pub fn a() {}\n".into())]);
    let mk = |name: &str, exempt: bool, created: &str| CrateCoverageInput {
        name: name.to_owned(),
        exempt_14d_freeze: exempt,
        created_on: d(created),
        base_pub_items: base_api.clone(),
        candidate_pub_items: base_api.clone(),
        positive_loc_non_test_change: false,
        has_recorded_debt_fix: false,
    };
    let crates = vec![
        mk("fchem-admit", false, "2026-11-20"),
        mk("fchem-claim", false, "2026-11-20"),
        mk("fchem-elements", false, "2026-11-20"),
        mk("fchem-formula", false, "2026-11-20"),
        mk("fchem-formulation", false, "2026-11-20"),
        mk("fchem-molgraph", false, "2026-11-20"),
        mk("fchem-packs", false, "2026-11-20"),
        mk("fchem-polymer", false, "2026-11-20"),
        mk("fchem-registry", false, "2026-11-20"),
        mk("fchem-runtime", false, "2026-11-20"),
        mk("fchem-specimen", false, "2026-11-20"),
        mk("fchem-vv", true, "2026-11-20"),
        mk("fchem-xcheck", false, "2026-12-15"),
    ];
    let v = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-19"),
        receipts,
        crates,
    });
    assert!(v.is_ok(), "unexpected findings: {:?}", v.findings);
    assert!(
        v.frozen_crates.is_empty(),
        "expected 0 frozen crates with fresh 2026-12-19 receipts, got {:?}",
        v.frozen_crates
    );
    assert!(v.records.iter().all(|r| r.absent_days == 0));
    for unfrozen in [
        "fchem-elements",
        "fchem-formulation",
        "fchem-molgraph",
        "fchem-packs",
        "fchem-polymer",
        "fchem-xcheck",
    ] {
        assert!(
            v.exercised_crates.contains(unfrozen),
            "M0 crate {unfrozen} must be genuinely exercised in fresh receipts"
        );
    }
    assert_eq!(
        v.exercised_crates.len(),
        12,
        "all 12 non-exempt M0 crates must be exercised (fchem-vv exempt), got {:?}",
        v.exercised_crates
    );
}

/// BD-068.13: planted 10-day `approaching-freeze` warning boundary (9d/10d/11d/13d/14d),
/// planted span-only & link-only `fchem-xcheck` rejection per BD-068.03, and CLI JSON output.
#[test]
fn bd_068_13_ten_day_warning_and_planted_span_only_xcheck_rejection() {
    let base_api = extract_pub_items_from_sources(&[("lib.rs".into(), "pub fn a() {}\n".into())]);
    let mk = |name: &str, created: &str| CrateCoverageInput {
        name: name.to_owned(),
        exempt_14d_freeze: false,
        created_on: d(created),
        base_pub_items: base_api.clone(),
        candidate_pub_items: base_api.clone(),
        positive_loc_non_test_change: false,
        has_recorded_debt_fix: false,
    };

    // 1. Boundary sweep: 9d -> no warning; 10d/11d/13d -> non-blocking warning naming crate + days
    //    remaining; 14d -> frozen (moved out of approaching_freeze into frozen_crates).
    let receipt_day = d("2026-12-01");
    let genuine_receipt = parse_receipt(
        "j-b-01/genuine.json",
        r#"{
          "recorded_on": "2026-12-01",
          "crates_linked": ["fchem-xcheck"],
          "crates_exercised": ["fchem-xcheck"],
          "stages": [
            {
              "id": "stoichiometry",
              "produced": [{"key":"stoichiometry_admission"}],
              "consumed": [
                {"crate":"fchem-xcheck","into":"quantity","operation":"check","target":"stoichiometry_admission"}
              ]
            }
          ]
        }"#,
        receipt_day,
    )
    .unwrap();

    for (eval_s, want_warn_remaining, want_frozen) in [
        ("2026-12-10", None, false),    // 9d: quiet
        ("2026-12-11", Some(4), false), // 10d: 4d remaining
        ("2026-12-12", Some(3), false), // 11d: 3d remaining (exact BD-068.13 arm)
        ("2026-12-14", Some(1), false), // 13d: 1d remaining
        ("2026-12-15", None, true),     // 14d: frozen
    ] {
        let v = evaluate(&JourneyCoverageInput {
            eval_date: d(eval_s),
            crates: vec![mk("fchem-xcheck", "2026-11-20")],
            receipts: vec![genuine_receipt.clone()],
        });
        assert!(v.is_ok(), "untouched crate never fails merge at {eval_s}");
        assert_eq!(v.frozen_crates.contains("fchem-xcheck"), want_frozen, "{eval_s}");
        match want_warn_remaining {
            Some(rem) => {
                assert_eq!(v.approaching_freeze.len(), 1, "{eval_s}");
                let w = &v.approaching_freeze[0];
                assert_eq!(w.crate_name, "fchem-xcheck");
                assert_eq!(w.days_remaining, rem);
                let rendered = xtask::check_journey_coverage::render(&v, false);
                assert!(
                    rendered.contains("approaching-freeze")
                        && rendered.contains("fchem-xcheck")
                        && rendered.contains(&format!("{rem}d remaining")),
                    "rendered text missing warning detail: {rendered}"
                );
            }
            None => assert!(
                v.approaching_freeze.is_empty(),
                "unexpected warning at {eval_s}: {:?}",
                v.approaching_freeze
            ),
        }
    }

    // 2. Planted span-only & link-only `fchem-xcheck` receipt MUST NOT count as genuine exercise
    //    (freezes at 14d despite appearing in `crates_linked` and `crates_exercised` with a span!).
    let spoofed_receipt = parse_receipt(
        "j-b-01/span_only_xcheck.json",
        r#"{
          "recorded_on": "2026-12-18",
          "crates_linked": ["fchem-xcheck"],
          "crates_exercised": ["fchem-xcheck"],
          "stages": [
            {
              "id": "stoichiometry",
              "produced": ["stoichiometry_admission"],
              "consumed": [
                {"crate": "fchem-xcheck", "into": "span"}
              ]
            }
          ]
        }"#,
        d("2026-12-18"),
    )
    .unwrap();
    assert!(
        !spoofed_receipt.genuinely_exercised.contains("fchem-xcheck"),
        "span-only fchem-xcheck MUST be rejected by parse_receipt"
    );
    let spoofed_verdict = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-19"),
        crates: vec![mk("fchem-xcheck", "2026-12-01")],
        receipts: vec![spoofed_receipt],
    });
    assert!(
        spoofed_verdict.frozen_crates.contains("fchem-xcheck"),
        "span-only fchem-xcheck receipt MUST still freeze at 18d"
    );
    assert!(
        spoofed_verdict.linked_only_crates.contains("fchem-xcheck"),
        "span-only fchem-xcheck must remain linked-only"
    );
}
