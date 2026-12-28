//! BD-068.02 (G-SUB-06, KILL-WEDGE-10): `xtask check-journey-coverage` planted & honest arms.

use std::collections::BTreeSet;

use xtask::check_journey_coverage::eval::{Rule, evaluate};
use xtask::check_journey_coverage::{
    CrateCoverageInput, JourneyCoverageInput, ReceiptCoverage, added_items,
    extract_pub_items_from_sources, parse_receipt,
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

/// One receipt, four days old. It links three crates and calls one for a span alone and for a quantity that its stage did
/// not produce. A stage took a quantity from the third.
const USED: &str = r#"{
    "recorded_on": "2026-12-10",
    "crates_linked": ["crate-linked-only", "crate-span-noop", "crate-consumed"],
    "crates_exercised": ["crate-span-noop", "crate-consumed"],
    "stages": [
        {
            "id": "s1",
            "produced": [{"key": "w_pcm"}],
            "consumed": [
                {"crate": "crate-span-noop", "operation": "weigh", "into": "span", "target": "w_pcm"},
                {"crate": "crate-consumed", "operation": "weigh", "into": "quantity", "target": "w_pcm"}
            ]
        },
        {
            "id": "s2-empty-noop",
            "produced": [],
            "consumed": [
                {"crate": "crate-span-noop", "operation": "weigh", "into": "quantity", "target": "w_pcm"}
            ]
        }
    ]
}"#;

/// Judges `name`, a crate as old as the freeze allows and ten days more, by [`USED`], and compares the record.
fn coverage_arm(name: &str, planted: bool) {
    let started = std::time::Instant::now();
    let receipt = parse_receipt("ledger/journeys/J-A-01/r.json", USED, d("2026-12-10")).unwrap();
    let api = extract_pub_items_from_sources(&[("lib.rs".into(), "pub fn a() {}\n".into())]);
    let verdict = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-14"),
        receipts: vec![receipt],
        crates: vec![CrateCoverageInput {
            name: name.to_owned(),
            exempt_14d_freeze: false,
            created_on: d("2026-11-20"),
            base_pub_items: api.clone(),
            candidate_pub_items: api,
            positive_loc_non_test_change: false,
            has_recorded_debt_fix: false,
        }],
    });
    let [record] = verdict.records.as_slice() else {
        panic!("one crate, one record: {:?}", verdict.records);
    };
    let seen = (
        record.frozen,
        record.test_disposition.as_str(),
        record.portfolio_action.as_str(),
        verdict.exercised_crates.contains(name),
    );
    let expected = if planted {
        (true, "CriterionNotMet", "Shelve", false)
    } else {
        (false, "CriterionMet", "Continue", true)
    };
    let direction = if planted { "planted" } else { "honest" };
    let line = xtask::journey::run_log::RunLine::check(
        "BD-068.03",
        format!("arm/coverage/{direction}"),
        started,
    )
    .input("receipt", xtask::journey::b3::digest(USED.as_bytes()))
    .outcome(if seen == expected { "PASS" } else { "FAIL" })
    .extra("case", format!("\"{name}\""))
    .render()
    .expect("a valid log line");
    println!("{line}");
    keep_log(&format!("bd_068_03_{name}.jsonl"), &[line]);
    assert_eq!(seen, expected, "arm/coverage/{direction} of {name}");
}

/// Planted (BD-068.03): no receipt names the crate, which is 24 days old.
#[test]
fn bd_068_03_planted_a_crate_no_journey_names_freezes() {
    coverage_arm("crate-absent-14d", true);
}

/// Planted (BD-068.03): the journeys link the crate and never call it.
#[test]
fn bd_068_03_planted_a_crate_that_is_only_linked_freezes() {
    coverage_arm("crate-linked-only", true);
}

/// Planted (BD-068.03): the crate's only calls emit a span and feed no quantity and no recorded refusal, although the
/// receipt lists it as exercised.
#[test]
fn bd_068_03_planted_a_crate_whose_only_call_is_a_no_op_freezes() {
    coverage_arm("crate-span-noop", true);
}

/// Honest (BD-068.03): a stage consumed what the crate's public operation returned.
#[test]
fn bd_068_03_honest_a_crate_whose_output_a_stage_consumed_passes() {
    coverage_arm("crate-consumed", false);
}

/// A crate for the surface cases: its root, a private module and a module of test helpers.
const LIB: &str = r#"//! A crate.
pub use inner::{Leaf, tree::{self, Node as Twig}};
mod inner;
#[cfg(test)]
mod helpers;
pub struct Foam;
pub struct Skin { pub width: f64, depth: f64 }
impl Foam {
    pub fn new() -> Self { Foam }
    pub(crate) fn cells(&self) -> usize { 3 }
}
#[cfg(feature = "lab")]
pub fn lab_only() {}
pub trait Law { fn rate(&self) -> f64; }
macro_rules! ids { ($($name:ident),*) => { $(pub struct $name(String);)* } }
ids!(Lot, Batch);
fn private() -> char { '{' }
"#;

/// What is changed, the text it replaces in `LIB` (the end of the file for an empty one), the new text, and the start of
/// the one new public item.
const GROWN: &[(&str, &str, &str, &str)] = &[
    ("a new item", "", "pub fn added() {}\n", "lib::fn added"),
    (
        "a name in a re-export group",
        "Leaf, ",
        "Leaf, Bud, ",
        "lib::use inner::Bud",
    ),
    (
        "a name in a nested group",
        "Node as Twig",
        "Node as Twig, Root",
        "lib::use inner::tree::Root",
    ),
    (
        "a private function made public",
        "fn private",
        "pub fn private",
        "lib::fn private",
    ),
    (
        "a crate-visible method made public",
        "pub(crate) fn",
        "pub fn",
        "lib::Foam::fn cells",
    ),
    (
        "a method that another type already has",
        "",
        "impl Skin { pub fn new() {} }\n",
        "lib::Skin::fn new",
    ),
    (
        "a condition lifted",
        "#[cfg(feature = \"lab\")]\n",
        "",
        "lib::fn lab_only",
    ),
    (
        "an item of a public trait",
        "f64; }",
        "f64; fn order(&self) -> u8 { 1 } }",
        "lib::Law::fn order",
    ),
    (
        "a generated item",
        "(Lot, Batch)",
        "(Lot, Batch, Roll)",
        "lib::ids! (b3:",
    ),
    (
        "a generator that makes more",
        "(String);",
        "(pub String);",
        "lib::macro_rules ids (b3:",
    ),
    (
        "a generated file",
        "",
        "include!(concat!(env!(\"OUT_DIR\"), \"/made.rs\"));\n",
        "lib::include! (b3:",
    ),
    (
        "a private module made public",
        "\nmod inner;",
        "\npub mod inner;",
        "lib::mod inner",
    ),
    (
        "a test module made part of the crate",
        "#[cfg(test)]\n",
        "",
        "helpers::fn sample",
    ),
];

/// Changes that add nothing public: what is changed, the text it replaces, the new text.
const KEPT: &[(&str, &str, &str)] = &[
    ("nothing", "", ""),
    (
        "items in comments",
        "",
        "// pub fn noted() {}\n/* pub fn noted() {} */\n",
    ),
    (
        "an item in a string",
        "",
        "const TEXT: &str = \"pub fn noted() {}\";\n",
    ),
    (
        "private items",
        "",
        "fn one() {}\npub(crate) fn two() {}\npub(super) struct Three;\n",
    ),
    (
        "a re-export group split up",
        "pub use inner::{Leaf, tree::{self, Node as Twig}};",
        "pub use inner::tree;\npub use inner::{\n    Leaf,\n    tree::Node as Twig,\n};",
    ),
    (
        "a condition added",
        "pub struct Foam;",
        "#[cfg(feature = \"lab\")]\npub struct Foam;",
    ),
    ("an item made private", "pub fn lab_only", "fn lab_only"),
    ("another body", "'{'", "'}'"),
    (
        "a generator call laid out anew",
        "ids!(Lot, Batch);",
        "ids!(\n    Lot, Batch\n);",
    ),
];

fn surface(lib: &str, helpers: &str) -> BTreeSet<String> {
    let inner = "pub struct Leaf;\npub mod tree {\n    pub struct Node;\n}\n";
    extract_pub_items_from_sources(&[
        ("helpers.rs".into(), helpers.into()),
        ("inner/mod.rs".into(), inner.into()),
        ("lib.rs".into(), lib.into()),
    ])
}

/// The findings on a crate without a journey for 20 days whose public surface went from `base` to `now`.
fn frozen_findings(base: &BTreeSet<String>, now: BTreeSet<String>) -> Vec<String> {
    let verdict = evaluate(&JourneyCoverageInput {
        eval_date: d("2026-12-21"),
        receipts: vec![],
        crates: vec![CrateCoverageInput {
            name: "fchem-polymer".into(),
            exempt_14d_freeze: false,
            created_on: d("2026-12-01"),
            base_pub_items: base.clone(),
            candidate_pub_items: now,
            positive_loc_non_test_change: false,
            has_recorded_debt_fix: true,
        }],
    });
    verdict.findings.iter().map(ToString::to_string).collect()
}

/// BD-068.02: each way in which the public surface of a frozen crate grows is one finding, and a change that adds
/// nothing public is none.
#[test]
fn bd_068_02_every_growth_of_the_public_surface_is_a_finding() {
    let started = std::time::Instant::now();
    let edited = |from: &str, to: &str| {
        if from.is_empty() {
            return format!("{LIB}{to}");
        }
        assert_eq!(LIB.matches(from).count(), 1, "{from:?} in the crate");
        LIB.replace(from, to)
    };
    let helpers = "pub fn sample() {}\n";
    let base = surface(LIB, helpers);
    let mut wrong = Vec::new();
    for &(what, from, to, item) in GROWN {
        let now = surface(&edited(from, to), helpers);
        let added = added_items(&base, &now);
        let found = frozen_findings(&base, now);
        if !matches!(&added[..], [one] if one.starts_with(item)) || found.len() != 1 {
            wrong.push(format!("{what}: new items {added:?}, findings {found:?}"));
        }
    }
    for &(what, from, to) in KEPT {
        let found = frozen_findings(&base, surface(&edited(from, to), helpers));
        if !found.is_empty() {
            wrong.push(format!("{what}: {found:?}"));
        }
    }
    let more = format!("{helpers}pub fn more() {{}}\n");
    let found = frozen_findings(&base, surface(LIB, &more));
    if !found.is_empty() {
        wrong.push(format!("a test helper: {found:?}"));
    }
    let line = xtask::journey::run_log::RunLine::check("BD-068.02", "g-sub-06/surface", started)
        .input("crate", xtask::journey::b3::digest(LIB.as_bytes()))
        .extra("grown", GROWN.len().to_string())
        .extra("kept", (KEPT.len() + 1).to_string())
        .outcome(if wrong.is_empty() { "PASS" } else { "FAIL" })
        .render()
        .expect("valid §56.0 log line");
    keep_log("bd_068_02_surface.jsonl", &[line]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Leaves the lines of a test where a run can collect them.
fn keep_log(name: &str, lines: &[String]) {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    xtask::check_substrate::write_lines(&path, lines).expect("write the log");
}

/// A receipt history. Days count from the first one, and a receipt has one draw for each crate, which says how its run
/// used it.
#[derive(Clone, Debug)]
struct History {
    judged_on: i64,
    judged_later: i64,
    /// The day a crate was created on, and whether the freeze exempts it.
    crates: Vec<(i64, bool)>,
    receipts: Vec<(i64, Vec<u64>)>,
}

/// How a history's receipts are told: as they are, with a link and a span for each unused crate, or without some of the
/// genuine uses.
#[derive(Clone, Copy)]
enum Told {
    AsIs,
    Noisy,
    Thinned,
}

/// A draw that neither uses nor links the crate.
const UNUSED: u64 = 1;

impl History {
    fn draw(next: &mut impl FnMut() -> u64) -> History {
        const CRATES: usize = 6;
        let judged_on = 15 + (next() % 30) as i64;
        let crates = (0..CRATES)
            .map(|_| ((next() % 25) as i64, next().is_multiple_of(11)))
            .collect();
        let count = 1 + next() % 6;
        let receipts = (0..count)
            .map(|_| {
                let day = (next() % (judged_on as u64 + 1)) as i64;
                (day, (0..CRATES).map(|_| next() & 31).collect())
            })
            .collect();
        History {
            judged_on,
            judged_later: judged_on + 1 + (next() % 20) as i64,
            crates,
            receipts,
        }
    }

    fn input(&self, told: Told, day: i64) -> JourneyCoverageInput {
        let first = d("2026-11-01").days_since_epoch();
        let date = |day: i64| UtcDate::from_days_since_epoch(first + day);
        let api = BTreeSet::from(["fn a".to_owned()]);
        let crates = self.crates.iter().enumerate();
        let receipts = self.receipts.iter();
        JourneyCoverageInput {
            eval_date: date(day),
            crates: crates
                .map(|(i, &(created, exempt))| CrateCoverageInput {
                    name: format!("c{i}"),
                    exempt_14d_freeze: exempt,
                    created_on: date(created),
                    base_pub_items: api.clone(),
                    candidate_pub_items: api.clone(),
                    positive_loc_non_test_change: false,
                    has_recorded_debt_fix: false,
                })
                .collect(),
            receipts: receipts
                .map(|(day, uses)| receipt_of(date(*day), uses, told))
                .collect(),
        }
    }

    /// The first rule that `frozen` breaks on this history.
    fn broken_rule(&self, frozen: Judge) -> Option<&'static str> {
        let judged = frozen(&self.input(Told::AsIs, self.judged_on));
        if judged != frozen(&self.input(Told::Noisy, self.judged_on)) {
            Some("links or span-only calls changed the frozen set")
        } else if !judged.is_subset(&frozen(&self.input(Told::Thinned, self.judged_on))) {
            Some("a genuine use less took a crate out of the frozen set")
        } else if !judged.is_subset(&frozen(&self.input(Told::AsIs, self.judged_later))) {
            Some("a later day took a crate out of the frozen set")
        } else {
            None
        }
    }

    /// Every history that is one step smaller.
    fn smaller(&self) -> Vec<History> {
        let mut out = Vec::new();
        for r in 0..self.receipts.len() {
            let mut h = self.clone();
            h.receipts.remove(r);
            out.push(h);
        }
        for c in 0..self.crates.len() {
            let mut h = self.clone();
            h.crates.remove(c);
            for (_, uses) in &mut h.receipts {
                uses.remove(c);
            }
            out.push(h);
        }
        for (r, (_, uses)) in self.receipts.iter().enumerate() {
            for c in (0..uses.len()).filter(|&c| uses[c] != UNUSED) {
                let mut h = self.clone();
                h.receipts[r].1[c] = UNUSED;
                out.push(h);
            }
        }
        out
    }

    /// The history left when no smaller one breaks a rule any more.
    fn shrunk(mut self, frozen: Judge) -> History {
        let fails = |h: &History| h.broken_rule(frozen).is_some();
        while let Some(less) = self.smaller().into_iter().find(fails) {
            self = less;
        }
        self
    }
}

fn receipt_of(day: UtcDate, uses: &[u64], told: Told) -> ReceiptCoverage {
    let noisy = matches!(told, Told::Noisy);
    let thinned = matches!(told, Told::Thinned);
    let (mut linked, mut exercised, mut consumed) = (Vec::new(), Vec::new(), Vec::new());
    for (i, bits) in uses.iter().enumerate() {
        let genuine = bits & 3 == 0;
        if noisy || bits & 4 != 0 {
            linked.push(format!("\"c{i}\""));
        }
        if noisy || genuine {
            exercised.push(format!("\"c{i}\""));
        }
        let (into, target) = match (genuine, bits & 8) {
            (true, 0) => ("quantity", "x"),
            (true, _) => ("refusal", "FCHEM-DATA-RIGHTS-PURPOSE"),
            (false, _) => ("span", "x"),
        };
        let told_of = if genuine {
            !thinned || bits & 16 == 0
        } else {
            noisy
        };
        if told_of {
            consumed.push(format!(
                r#"{{"crate":"c{i}","operation":"read","into":"{into}","target":"{target}"}}"#
            ));
        }
    }
    let text = format!(
        r#"{{"recorded_on":"{day}","crates_linked":[{}],"crates_exercised":[{}],"stages":[{{
            "id":"s","produced":[{{"key":"x"}}],"consumed":[{}],
            "outcome":{{"kind":"Refused","code":"FCHEM-DATA-RIGHTS-PURPOSE"}}}}]}}"#,
        linked.join(","),
        exercised.join(","),
        consumed.join(",")
    );
    parse_receipt("history.json", &text, day).expect("a well-formed receipt")
}

/// Reads the frozen crates off an input.
type Judge = fn(&JourneyCoverageInput) -> BTreeSet<String>;

fn frozen_crates(input: &JourneyCoverageInput) -> BTreeSet<String> {
    let records = evaluate(input).records;
    let frozen = records.into_iter().filter(|r| r.frozen);
    frozen.map(|r| r.crate_name).collect()
}

const CASES: usize = 1_000;
const SEED: u64 = 0x0068_0004_1000;

/// `CASES` drawn histories against `frozen`. A failure names the seed, the case, the broken rule and the shrunk history.
fn property(frozen: Judge) -> Result<(), (String, History)> {
    let mut state = SEED;
    let mut next = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    for case in 0..CASES {
        let history = History::draw(&mut next);
        if history.broken_rule(frozen).is_some() {
            let small = history.shrunk(frozen);
            let rule = small.broken_rule(frozen).unwrap_or("no rule");
            let report = format!("seed={SEED:#x} case={case}: {rule}; shrunk to {small:?}");
            return Err((report, small));
        }
    }
    Ok(())
}

/// BD-068.04: over 1,000 seeded receipt histories a link or a span-only call never changes the frozen set, and neither a
/// genuine use less nor a later day takes a crate out of it.
#[test]
fn bd_068_04_property_1000_seeded_receipt_histories() {
    let started = std::time::Instant::now();
    let result = property(frozen_crates);
    let seed = xtask::journey::b3::digest(&SEED.to_le_bytes());
    let line = xtask::journey::run_log::RunLine::check("BD-068.04", "g-sub-06/property", started)
        .input("seed_0x6800041000", seed)
        .extra("cases", CASES.to_string())
        .extra("seed", format!("\"{SEED:#x}\""))
        .outcome(if result.is_ok() { "PASS" } else { "FAIL" })
        .render()
        .expect("valid §56.0 log line");
    keep_log("bd_068_04_property.jsonl", &[line]);
    if let Err((report, _)) = result {
        panic!("{report}");
    }
}

/// BD-068.04: a judge that takes a linked crate for a used one fails the property, and the report names the seed and a
/// history of one crate and one receipt.
#[test]
fn bd_068_04_a_failure_names_its_seed_and_a_shrunk_history() {
    let links_count = |input: &JourneyCoverageInput| {
        let mut input = input.clone();
        for receipt in &mut input.receipts {
            let linked = receipt.crates_linked.iter().cloned();
            receipt.genuinely_exercised.extend(linked);
        }
        frozen_crates(&input)
    };
    let (report, small) = property(links_count).expect_err("the planted judge must fail");
    let left = (small.crates.len(), small.receipts.len());
    assert_eq!(left, (1, 1), "{report}");
    assert!(
        report.starts_with("seed=0x6800041000 case=") && report.contains("shrunk to History {"),
        "{report}"
    );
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
