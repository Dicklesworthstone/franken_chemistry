//! CGR-05 rule tests (BD-060.01; plan §48.13): history rows are appended and never edited, each semantics has its own
//! rule (`exact` never changes, `numerical` keeps a decade above its enclosure, `statistical` needs a new record),
//! arms are separate entries, sealed regions are never requalified in place, a TaskSpec threshold is not an entry
//! (PD-454), a thin-margin gate is not in a `live_default` battery, and the committed file passes its static rules.
//! Every case runs over injected texts and calls no git, except the `--base REV` CLI case, which builds its own scratch
//! repository under `CARGO_TARGET_TMPDIR` (never the workspace's `.git`).

mod ratchet_support;
#[path = "ci_support/scratch_git.rs"]
mod scratch_git;

use std::collections::{BTreeMap, BTreeSet};

use ratchet_support::{
    cgr05, cgr05_with, cli, fixture, fixtures, gates, oc_fixtures, rules, scratch, swap, ws_root,
    ws_text,
};
use xtask::ratchet::cli::live_default_map;
use xtask::ratchet::gate_tolerances::{Change, TolInput, TolVerdict, check_tolerances};
use xtask::ratchet::tol_file::{EntryKey, TolFile};

fn base() -> String {
    fixture("cgr05_base.toml")
}

fn k(gate: &str, arm: Option<&str>) -> EntryKey {
    EntryKey {
        gate: gate.to_owned(),
        arm: arm.map(str::to_owned),
    }
}

fn entry_rules(v: &TolVerdict, key: &EntryKey) -> BTreeSet<&'static str> {
    rules(v.report(key).expect("reported").findings.iter())
}

const ROW_II: &str = "  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]";

fn append_row_ii(text: &str, row: &str) -> String {
    swap(
        text,
        ROW_II,
        &format!(
            "  {{ change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" }},\n  {row}\n]\n\n[gate.\"G-VV-CG5-05\"]"
        ),
    )
}

const GOOD_ROW: &str = "{ change = \"requalified\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"xtask/tests/cgr_05_rules.rs\" },";

const EXACT: &str = r#"schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-VV-CG0-01"]
semantics = "exact"
quantity  = "violations"
bound     = 0
history = [
  { change = "initial", phase = "M0", bead = "BD-058.01", evidence = "xtask/tests/cgr_05_rules.rs" },
]
"#;

#[test]
fn committed_tolerance_file_passes_its_static_rules_against_the_real_register_and_claims() {
    let text = ws_text("crates/fchem-vv/fchem-gate-tolerances.toml");
    let live = live_default_map(&ws_text("fchem-claims.json")).expect("claims parse");
    let v = cgr05_with(None, &text, &live);
    let fs: Vec<String> = v.findings().map(ToString::to_string).collect();
    assert!(fs.is_empty(), "{fs:#?}");
    assert!(!v.base_checked);
    assert!(v.reports.iter().all(|r| r.change == Change::Unknown));
    let again = cgr05_with(Some(&text), &text, &live);
    assert!(again.is_ok());
    assert!(again.reports.iter().all(|r| r.change == Change::Unchanged));
}

const NUM: &str = r#"schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-VV-CG1-02"]
semantics        = "numerical"
quantity         = "q"
bound            = 0.2
error_enclosure  = 1e-12
honest_residual  = 0.0
planted_residual = 1.34
margin_class     = "thin-margin"
history = [
  { change = "initial", phase = "M0", bead = "BD-058.03", evidence = "xtask/tests/cgr_05_rules.rs" },
]
"#;

const FLOOR_ROW: &str = "{ change = \"detection-floor\", phase = \"M1\", bead = \"FW-60.01\", evidence = \"xtask/tests/cgr_05_rules.rs\" },";

fn with_floor(floor: Option<&str>, evidence: Option<&str>, row: bool) -> String {
    let mut fields = String::new();
    if let Some(f) = floor {
        fields.push_str(&format!("detection_floor  = {f}\n"));
    }
    if let Some(e) = evidence {
        fields.push_str(&format!("floor_evidence   = \"{e}\"\n"));
    }
    let now = swap(NUM, "history = [\n", &format!("{fields}history = [\n"));
    if row {
        swap(
            &now,
            "evidence = \"xtask/tests/cgr_05_rules.rs\" },\n]",
            &format!("evidence = \"xtask/tests/cgr_05_rules.rs\" }},\n  {FLOOR_ROW}\n]"),
        )
    } else {
        now
    }
}

/// FW-60.01: a detection floor sits in (bound, 1.1 bound], comes with a test path that resolves, and is added through
/// an appended history row like any other change to an entry (an FW bead id is a bead).
#[test]
fn detection_floors_sit_one_sweep_step_above_the_bound_and_arrive_with_a_history_row() {
    let key = k("G-VV-CG1-02", None);
    let test = "xtask/tests/cgr_05_rules.rs::detection_floors";
    assert!(cgr05(None, NUM).is_ok());
    let good = with_floor(Some("0.22"), Some(test), true);
    let v = cgr05(Some(NUM), &good);
    let fs: Vec<String> = v.findings().map(ToString::to_string).collect();
    assert!(fs.is_empty(), "{fs:#?}");
    assert_eq!(v.report(&key).expect("reported").change, Change::Changed);
    assert_eq!(
        entry_rules(
            &cgr05(Some(NUM), &with_floor(Some("0.22"), Some(test), false)),
            &key
        ),
        BTreeSet::from(["cgr-05/no-history-row"])
    );
    for (floor, evidence, rule) in [
        (Some("0.4"), Some(test), "cgr-05/floor-off-bound"),
        (Some("0.2"), Some(test), "cgr-05/floor-off-bound"),
        (Some("0.15"), Some(test), "cgr-05/floor-off-bound"),
        (Some("0.22"), None, "cgr-05/floor-incomplete"),
        (None, Some(test), "cgr-05/floor-incomplete"),
        (
            Some("0.22"),
            Some("trust me"),
            "cgr-05/floor-evidence-unresolved",
        ),
        (
            Some("0.22"),
            Some("xtask/tests/no_such_test.rs"),
            "cgr-05/floor-evidence-unresolved",
        ),
    ] {
        assert_eq!(
            entry_rules(&cgr05(None, &with_floor(floor, evidence, true)), &key),
            BTreeSet::from([rule]),
            "floor {floor:?} evidence {evidence:?}"
        );
    }
    // The exact upper edge, 1.1 bounds, is admitted (decimal arithmetic, no rounding).
    assert!(cgr05(None, &with_floor(Some("0.22"), Some(test), true)).is_ok());
    assert_eq!(
        entry_rules(
            &cgr05(None, &with_floor(Some("0.2200001"), Some(test), true)),
            &key
        ),
        BTreeSet::from(["cgr-05/floor-off-bound"])
    );
}

#[test]
fn exact_bound_never_changes_even_with_a_history_row() {
    let now = swap(EXACT, "bound     = 0", "bound     = 1");
    let now = swap(
        &now,
        "evidence = \"xtask/tests/cgr_05_rules.rs\" },\n]",
        &format!("evidence = \"xtask/tests/cgr_05_rules.rs\" }},\n  {GOOD_ROW}\n]"),
    );
    let v = cgr05(Some(EXACT), &now);
    assert_eq!(
        entry_rules(&v, &k("G-VV-CG0-01", None)),
        BTreeSet::from(["cgr-05/exact-changed", "cgr-05/exact-bound-nonzero"])
    );
    assert!(cgr05(Some(EXACT), EXACT).is_ok());
}

#[test]
fn numerical_loosening_after_the_honest_residual_grew_fails() {
    let now = swap(
        &base(),
        "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "bound            = 1e-9\nerror_enclosure  = 1e-14\nhonest_residual  = 2e-10\nplanted_residual = 0.405465\nmargin_class     = \"thin-margin\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    let now = append_row_ii(&now, GOOD_ROW);
    let v = cgr05(Some(&base()), &now);
    assert_eq!(
        entry_rules(&v, &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/loosened-past-honest"])
    );
}

#[test]
fn numerical_static_rules_catch_honest_planted_and_margin_class_errors() {
    let b = base();
    let honest = swap(
        &b,
        "honest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG0-05\".arm.\"ii\"]",
        "honest_residual  = 2e-10\nplanted_residual = 0.405465\nmargin_class     = \"thin-margin\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG0-05\".arm.\"ii\"]",
    );
    assert_eq!(
        entry_rules(&cgr05(None, &honest), &k("G-VV-CG0-05", Some("i"))),
        BTreeSet::from(["cgr-05/honest-not-passing"])
    );
    let planted = swap(
        &b,
        "planted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "planted_residual = 1e-10\nmargin_class     = \"thin-margin\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    assert_eq!(
        entry_rules(&cgr05(None, &planted), &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/planted-not-detected"])
    );
    let class = swap(
        &b,
        "margin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "margin_class     = \"thin-margin\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    assert_eq!(
        entry_rules(&cgr05(None, &class), &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/margin-class"])
    );
}

#[test]
fn thin_margin_gate_cannot_sit_in_a_live_default_battery() {
    let thin = swap(
        &base(),
        "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "bound            = 5e-11\nerror_enclosure  = 1e-14\nhonest_residual  = 1e-11\nplanted_residual = 0.405465\nmargin_class     = \"thin-margin\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    assert!(cgr05(None, &thin).is_ok());
    let live = BTreeMap::from([("G-VV-CG0-05".to_owned(), vec!["fixture-row".to_owned()])]);
    let v = cgr05_with(None, &thin, &live);
    assert_eq!(
        entry_rules(&v, &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/thin-margin-live-default"])
    );
    assert!(
        entry_rules(&v, &k("G-VV-CG0-05", Some("i"))).is_empty(),
        "a wide arm of the same gate passes"
    );
}

#[test]
fn history_rows_are_appended_never_edited_or_removed() {
    let honest = fixture("cgr05_pd56_honest.toml");
    let edited = swap(
        &honest,
        "phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n  { change = \"loosen",
        "phase = \"M1\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n  { change = \"loosen",
    );
    let ii = k("G-VV-CG0-05", Some("ii"));
    assert!(entry_rules(&cgr05(Some(&honest), &edited), &ii).contains("cgr-05/history-edited"));
    let removed = entry_rules(&cgr05(Some(&honest), &base()), &ii);
    assert!(removed.contains("cgr-05/history-removed"), "{removed:?}");
    let bad_bead = append_row_ii(
        &swap(
            &base(),
            "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
            "bound            = 1e-9\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        ),
        "{ change = \"loosen\", phase = \"M0\", bead = \"fc-1234\", evidence = \"docs/no/such/record.md\" },",
    );
    assert_eq!(
        entry_rules(&cgr05(Some(&base()), &bad_bead), &ii),
        BTreeSet::from([
            "cgr-05/history-row-malformed",
            "cgr-05/history-evidence-unresolved"
        ])
    );
}

#[test]
fn arms_are_separate_entries_and_a_new_arm_needs_its_initial_row() {
    let with_iii = format!(
        "{}\n[gate.\"G-VV-CG0-05\".arm.\"iii\"]\nsemantics = \"numerical\"\nquantity = \"q\"\nbound = 1e-10\nerror_enclosure = 1e-14\nhonest_residual = 0.0\nplanted_residual = 0.4\nmargin_class = \"wide\"\nhistory = [\n  {GOOD_ROW}\n]\n",
        base()
    );
    let v = cgr05(Some(&base()), &with_iii);
    let iii = k("G-VV-CG0-05", Some("iii"));
    assert_eq!(v.report(&iii).expect("iii").change, Change::New);
    assert_eq!(
        entry_rules(&v, &iii),
        BTreeSet::from(["cgr-05/initial-missing"])
    );
    assert_eq!(
        v.report(&k("G-VV-CG0-05", Some("i"))).expect("i").change,
        Change::Unchanged
    );
    let ok = swap(
        &with_iii,
        &format!("history = [\n  {GOOD_ROW}\n]"),
        "history = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"xtask/tests/cgr_05_rules.rs\" },\n]",
    );
    assert!(cgr05(Some(&base()), &ok).is_ok());
}

#[test]
fn removed_entry_and_semantics_change_fail_closed() {
    let removed = swap(
        &base(),
        "[gate.\"G-VV-CG0-05\".arm.\"ii\"]",
        "[gate.\"G-VV-CG0-05\".arm.\"ii-renamed\"]",
    );
    let v = cgr05(Some(&base()), &removed);
    assert!(v.has_rule("cgr-05/entry-removed"));
    assert_eq!(
        v.report(&k("G-VV-CG0-05", Some("ii"))).expect("ii").change,
        Change::Removed
    );
    let sem = swap(
        &base(),
        "semantics        = \"numerical\"\nquantity         = \"abs_cycle_affinity\"\nbound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"",
        "semantics        = \"exact\"\nquantity         = \"abs_cycle_affinity\"\nbound            = 0",
    );
    let sem = append_row_ii(&sem, GOOD_ROW);
    assert_eq!(
        entry_rules(&cgr05(Some(&base()), &sem), &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/semantics-changed"])
    );
}

#[test]
fn lowering_an_error_enclosure_fails_closed() {
    let now = swap(
        &base(),
        "error_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "error_enclosure  = 1e-15\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    let now = append_row_ii(&now, GOOD_ROW);
    assert_eq!(
        entry_rules(&cgr05(Some(&base()), &now), &k("G-VV-CG0-05", Some("ii"))),
        BTreeSet::from(["cgr-05/enclosure-lowered"])
    );
}

const SEALED: &str = r#"schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-RUNG-13"]
semantics        = "numerical"
quantity         = "k1_effect"
bound            = 1e-6
error_enclosure  = 1e-12
honest_residual  = 0.0
planted_residual = 0.5
margin_class     = "wide"
sealed_design    = "K1-design-2026-12"
history = [
  { change = "initial", phase = "M0", bead = "BD-060.01", evidence = "xtask/tests/cgr_05_rules.rs" },
]
"#;

#[test]
fn a_sealed_region_is_requalified_only_with_a_new_sealed_design() {
    let g = k("G-RUNG-13", None);
    let undeclared = swap(SEALED, "sealed_design    = \"K1-design-2026-12\"\n", "");
    assert_eq!(
        entry_rules(&cgr05(None, &undeclared), &g),
        BTreeSet::from(["cgr-05/sealed-undeclared"])
    );
    let row = "evidence = \"xtask/tests/cgr_05_rules.rs\" },\n  { change = \"requalified\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"xtask/tests/cgr_05_rules.rs\" },\n]";
    let in_place = swap(
        &swap(SEALED, "bound            = 1e-6", "bound            = 1e-5"),
        "evidence = \"xtask/tests/cgr_05_rules.rs\" },\n]",
        row,
    );
    assert_eq!(
        entry_rules(&cgr05(Some(SEALED), &in_place), &g),
        BTreeSet::from(["cgr-05/sealed-in-place"])
    );
    let fresh = swap(&in_place, "K1-design-2026-12", "K1-design-2027-03");
    assert!(cgr05(Some(SEALED), &fresh).is_ok());
}

#[test]
fn a_taskspec_threshold_is_not_a_tolerance_entry() {
    let task = format!("{EXACT}\n[task.\"T-J-A-01\"]\nthreshold = 0.5\n");
    let v = cgr05(None, &task);
    assert!(v.has_rule("cgr-05/taskspec-entry"), "{:?}", v.rules());
    let unknown = swap(
        EXACT,
        "[gate.\"G-VV-CG0-01\"]",
        "[gate.\"TASK-J-A-01-THRESHOLD\"]",
    );
    assert_eq!(
        entry_rules(&cgr05(None, &unknown), &k("TASK-J-A-01-THRESHOLD", None)),
        BTreeSet::from(["cgr-05/unknown-gate"])
    );
}

fn stat_input(base_rec: &str, now_rec: &str, base_text: &str, now_text: &str) -> TolVerdict {
    let b = TolFile::parse(base_text).expect("base");
    let n = TolFile::parse(now_text).expect("now");
    let mut base_oc = oc_fixtures();
    let mut now_oc = oc_fixtures();
    base_oc.insert("oc/x.toml".to_owned(), base_rec.to_owned());
    now_oc.insert("oc/x.toml".to_owned(), now_rec.to_owned());
    let g = gates();
    check_tolerances(&TolInput {
        base: Some(&b),
        now: &n,
        base_oc: &base_oc,
        now_oc: &now_oc,
        gates: &g,
        live_default: &BTreeMap::new(),
        exists: None,
    })
}

#[test]
fn statistical_records_are_resolved_matched_and_stated_exactly() {
    let st = k("G-VV-CG5-05", None);
    let missing = swap(
        &base(),
        "oc_record                  = \"oc/cg5_05_n500_k11.toml\"",
        "oc_record                  = \"oc/absent.toml\"",
    );
    assert_eq!(
        entry_rules(&cgr05(None, &missing), &st),
        BTreeSet::from(["cgr-05/oc-record-missing"])
    );
    let stale = swap(
        &base(),
        "accept_max_honest_failures = 11",
        "accept_max_honest_failures = 12",
    );
    let stale = swap(
        &stale,
        "evidence = \"oc/cg5_05_n500_k11.toml\" },\n]",
        &format!("evidence = \"oc/cg5_05_n500_k11.toml\" }},\n  {GOOD_ROW}\n]"),
    );
    assert!(entry_rules(&cgr05(Some(&base()), &stale), &st).contains("cgr-05/oc-record-stale"));
    let rec = fixture("oc/cg5_05_n500_k11.toml");
    let lied = swap(
        &rec,
        "false_rejection = 0.0052080443",
        "false_rejection = 0.0040000000",
    );
    let at_x = swap(
        &base(),
        "oc/cg5_05_n500_k11.toml\"\nhistory",
        "oc/x.toml\"\nhistory",
    );
    assert_eq!(
        entry_rules(&stat_input(&rec, &lied, &at_x, &at_x), &st),
        BTreeSet::from(["cgr-05/oc-stated-mismatch"])
    );
}

#[test]
fn k12_loosening_fails_on_detection_and_registered_characteristics_are_frozen() {
    let st = k("G-VV-CG5-05", None);
    let k12 = swap(
        &base(),
        "accept_max_honest_failures = 11\noc_record                  = \"oc/cg5_05_n500_k11.toml\"",
        "accept_max_honest_failures = 12\noc_record                  = \"oc/cg5_05_n500_k12.toml\"",
    );
    let k12 = swap(
        &k12,
        "evidence = \"oc/cg5_05_n500_k11.toml\" },\n]",
        &format!("evidence = \"oc/cg5_05_n500_k11.toml\" }},\n  {GOOD_ROW}\n]"),
    );
    let v = cgr05(Some(&base()), &k12);
    assert_eq!(
        entry_rules(&v, &st),
        BTreeSet::from(["cgr-05/oc-detection"])
    );
    let det = v
        .report(&st)
        .and_then(|r| r.recomputed.clone())
        .and_then(|r| r.detection)
        .expect("detection");
    assert_eq!(det.to_fixed(4), "0.7362");
    let rec12 = fixture("oc/cg5_05_n500_k12.toml");
    let lowered = swap(&rec12, "min_detection = 0.80", "min_detection = 0.70");
    let at_x = swap(
        &k12,
        "oc/cg5_05_n500_k12.toml\"\nhistory",
        "oc/x.toml\"\nhistory",
    );
    let base_x = swap(
        &base(),
        "oc/cg5_05_n500_k11.toml\"\nhistory",
        "oc/x.toml\"\nhistory",
    );
    let rules_x = entry_rules(
        &stat_input(
            &fixture("oc/cg5_05_n500_k11.toml"),
            &lowered,
            &base_x,
            &at_x,
        ),
        &st,
    );
    assert_eq!(
        rules_x,
        BTreeSet::from(["cgr-05/oc-characteristics-changed"])
    );
}

#[test]
fn registered_characteristics_are_frozen_even_when_the_region_does_not_move() {
    // PD-451 in two steps: first weaken the record's registered characteristics with the region unchanged, then
    // tighten K <= 11 to K <= 5 against the weakened ones. The first step must already fail.
    let st = k("G-VV-CG5-05", None);
    let rec = fixture("oc/cg5_05_n500_k11.toml");
    let weakened = swap(
        &swap(
            &rec,
            "max_false_rejection = 0.01",
            "max_false_rejection = 0.5",
        ),
        "min_detection = 0.80",
        "min_detection = 0.50",
    );
    let at_x = swap(
        &base(),
        "oc/cg5_05_n500_k11.toml\"\nhistory",
        "oc/x.toml\"\nhistory",
    );
    let v = stat_input(&rec, &weakened, &at_x, &at_x);
    assert_eq!(v.report(&st).expect("stat").change, Change::Unchanged);
    assert_eq!(
        entry_rules(&v, &st),
        BTreeSet::from(["cgr-05/oc-characteristics-changed"])
    );
    // The same record moved to a new path is the same change.
    let at_y = swap(
        &base(),
        "oc/cg5_05_n500_k11.toml\"\nhistory",
        "oc/y.toml\"\nhistory",
    );
    let b = TolFile::parse(&at_x).expect("base");
    let n = TolFile::parse(&at_y).expect("now");
    let base_oc = BTreeMap::from([("oc/x.toml".to_owned(), rec.clone())]);
    let now_oc = BTreeMap::from([("oc/y.toml".to_owned(), weakened.clone())]);
    let g = gates();
    let moved = check_tolerances(&TolInput {
        base: Some(&b),
        now: &n,
        base_oc: &base_oc,
        now_oc: &now_oc,
        gates: &g,
        live_default: &BTreeMap::new(),
        exists: None,
    });
    assert_eq!(
        entry_rules(&moved, &st),
        BTreeSet::from(["cgr-05/oc-characteristics-changed"])
    );
    // An unchanged record still passes.
    assert!(stat_input(&rec, &rec, &at_x, &at_x).is_ok());
}

#[test]
fn a_power_analysis_removed_in_place_fails_even_with_the_region_unchanged() {
    // Dropping `alternative_rate`, `min_detection` and `detection` leaves the region and the null characteristics alone
    // but unregisters the detection requirement PD-451's second arm relies on. The candidate record's static rule
    // catches it, so the removal is never silent (and is reported once, not again as a characteristics change).
    let st = k("G-VV-CG5-05", None);
    let rec = fixture("oc/cg5_05_n500_k11.toml");
    let no_power: String = rec
        .lines()
        .filter(|l| {
            !["alternative_rate = ", "min_detection = ", "detection = "]
                .iter()
                .any(|p| l.starts_with(p))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(
        rec.lines().count() - no_power.lines().count(),
        3,
        "the fixture premise: a three-line power analysis"
    );
    let at_x = swap(
        &base(),
        "oc/cg5_05_n500_k11.toml\"\nhistory",
        "oc/x.toml\"\nhistory",
    );
    let v = stat_input(&rec, &no_power, &at_x, &at_x);
    let r = v.report(&st).expect("stat");
    assert_eq!(r.change, Change::Unchanged);
    assert_eq!(
        entry_rules(&v, &st),
        BTreeSet::from(["cgr-05/no-power-analysis"])
    );
    // Registering a power analysis where none was registered adds a characteristic; it is not flagged.
    let added = stat_input(&no_power, &rec, &at_x, &at_x);
    assert!(added.is_ok(), "{:#?}", added.report(&st));
}

#[test]
fn appended_history_evidence_names_a_resolving_workspace_path() {
    let ii = k("G-VV-CG0-05", Some("ii"));
    let loosened = swap(
        &base(),
        "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "bound            = 1e-9\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    for evidence in [
        "trust me",
        "BD-060.01 reviewed it",
        "/etc/hosts",
        "xtask/../xtask/tests/cgr_05.rs",
    ] {
        let row = format!(
            "{{ change = \"loosen\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"{evidence}\" }},"
        );
        let v = cgr05(Some(&base()), &append_row_ii(&loosened, &row));
        assert_eq!(
            entry_rules(&v, &ii),
            BTreeSet::from(["cgr-05/history-evidence-unresolved"]),
            "{evidence}"
        );
    }
    let ok = append_row_ii(
        &loosened,
        "{ change = \"loosen\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"xtask/tests/cgr_05_rules.rs::appended_history_evidence_names_a_resolving_workspace_path; xtask/tests/cgr_05.rs\" },",
    );
    assert!(cgr05(Some(&base()), &ok).is_ok());
}

/// History evidence names workspace files at any depth and never a directory. A root-level record
/// (`fchem-claims.json`) was refused as "names no workspace path" because it holds no `/`; a directory
/// (`docs/delivery/`, `xtask/tests/`) passed because existence accepted any directory, though it names no record (the
/// CGR-08 close-reason rule refuses the bare `docs/delivery/` the same way). Prose, `.` and a bare directory name
/// still name nothing.
#[test]
fn history_evidence_is_a_file_at_any_depth_and_never_a_directory() {
    let ii = k("G-VV-CG0-05", Some("ii"));
    let loosened = swap(
        &base(),
        "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
        "bound            = 1e-9\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]",
    );
    let row = |evidence: &str| {
        format!(
            "{{ change = \"loosen\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"{evidence}\" }},"
        )
    };
    assert!(
        ws_root().join("fchem-claims.json").is_file() && ws_root().join("docs/delivery").is_dir(),
        "the fixture premise: a root-level record and a directory under docs/"
    );
    for evidence in [
        "fchem-claims.json",
        "fchem-claims.json::rows; xtask/tests/cgr_05.rs",
    ] {
        let v = cgr05(Some(&base()), &append_row_ii(&loosened, &row(evidence)));
        assert!(v.is_ok(), "{evidence}: {:#?}", v.report(&ii));
    }
    for evidence in [
        "docs/delivery/",
        "xtask/tests/",
        "xtask/tests",
        ".",
        "xtask",
    ] {
        let v = cgr05(Some(&base()), &append_row_ii(&loosened, &row(evidence)));
        assert_eq!(
            entry_rules(&v, &ii),
            BTreeSet::from(["cgr-05/history-evidence-unresolved"]),
            "{evidence}"
        );
    }
    // The CLI resolves evidence the same way: a new entry's rows against a base file without it.
    let dir = scratch("cgr05-evidence-files");
    std::fs::create_dir_all(dir.join("ev")).expect("mkdir");
    std::fs::write(dir.join("ev/record.md"), "record\n").expect("write");
    std::fs::write(dir.join("record.md"), "record\n").expect("write");
    let base_file = dir.join("base.toml");
    std::fs::write(
        &base_file,
        "schema = \"franken-chemistry-gate-tolerances-v1\"\n",
    )
    .expect("write");
    let gates_path = ws_root().join("crates/fchem-vv/registers/gates.txt");
    for (evidence, ok) in [
        ("ev/record.md", true),
        ("record.md", true),
        ("ev/", false),
        ("ev", false),
    ] {
        let file = dir.join("tol.toml");
        std::fs::write(
            &file,
            EXACT.replace("xtask/tests/cgr_05_rules.rs", evidence),
        )
        .expect("write");
        let (code, out, err) = cli(&[
            "check-tolerances",
            "--workspace-root",
            dir.to_str().expect("utf-8"),
            "--file",
            file.to_str().expect("utf-8"),
            "--gates",
            gates_path.to_str().expect("utf-8"),
            "--base-file",
            base_file.to_str().expect("utf-8"),
        ]);
        assert_eq!(code == 0, ok, "{evidence}: exit {code}\n{out}\n{err}");
        if !ok {
            assert!(
                code == 1 && format!("{out}{err}").contains("cgr-05/history-evidence-unresolved"),
                "{evidence}: exit {code}\n{out}\n{err}"
            );
        }
    }
}

#[test]
fn base_file_with_statistical_entries_needs_its_base_oc_records() {
    let fx = fixtures();
    let base_file = fx.join("cgr05_base.toml");
    let (s, w) = (ws_root(), base_file.to_str().expect("utf-8"));
    let common = [
        "check-tolerances",
        "--workspace-root",
        s.to_str().expect("utf-8"),
        "--file",
        w,
        "--oc-dir",
        fx.to_str().expect("utf-8"),
        "--base-file",
        w,
    ];
    let (code, out, err) = cli(&common);
    assert_eq!(code, 2, "{out}\n{err}");
    assert!(
        err.contains("has statistical entries: give their base OC records with --base-oc-dir"),
        "{err}"
    );
    let mut with_dir = common.to_vec();
    with_dir.extend(["--base-oc-dir", fx.to_str().expect("utf-8")]);
    let (code, out, err) = cli(&with_dir);
    assert_eq!(
        code, 0,
        "an unchanged file against itself passes\n{out}\n{err}"
    );
}

/// `--base-oc-dir` must hold every base record the base file names. A directory without them (a wrong path) left the
/// statistical entry's registered characteristics uncompared: a candidate that weakened `max_false_rejection` and
/// `min_detection` in place, with a history row, passed (exit 0) where the right directory fails it.
#[test]
fn a_base_oc_dir_missing_a_base_record_is_refused() {
    let fx = fixtures();
    let rec = fixture("oc/cg5_05_n500_k11.toml");
    let weakened = swap(
        &swap(
            &rec,
            "max_false_rejection = 0.01",
            "max_false_rejection = 0.5",
        ),
        "min_detection = 0.80",
        "min_detection = 0.50",
    );
    let cand = scratch("cgr05-base-oc-missing");
    let empty = scratch("cgr05-base-oc-empty");
    std::fs::create_dir_all(cand.join("oc")).expect("mkdir");
    std::fs::write(cand.join("oc/cg5_05_n500_k11.toml"), &weakened).expect("write");
    let file = cand.join("tol.toml");
    std::fs::write(
        &file,
        swap(
            &base(),
            "evidence = \"oc/cg5_05_n500_k11.toml\" },\n]",
            "evidence = \"oc/cg5_05_n500_k11.toml\" },\n  { change = \"requalified\", phase = \"M0\", bead = \"BD-060.01\", evidence = \"oc/cg5_05_n500_k11.toml\" },\n]",
        ),
    )
    .expect("write");
    let (s, base_file) = (ws_root(), fx.join("cgr05_base.toml"));
    let run = |base_oc: &std::path::Path| {
        cli(&[
            "check-tolerances",
            "--workspace-root",
            s.to_str().expect("utf-8"),
            "--file",
            file.to_str().expect("utf-8"),
            "--oc-dir",
            cand.to_str().expect("utf-8"),
            "--base-file",
            base_file.to_str().expect("utf-8"),
            "--base-oc-dir",
            base_oc.to_str().expect("utf-8"),
        ])
    };
    let (code, out, err) = run(&empty);
    assert_eq!(code, 2, "a missing base record is refused\n{out}\n{err}");
    assert!(
        err.contains("base OC record `oc/cg5_05_n500_k11.toml` is unreadable under --base-oc-dir"),
        "{err}"
    );
    // With the base records the in-place weakening is caught.
    let (code, out, err) = run(&fx);
    assert_eq!(code, 1, "{out}\n{err}");
    assert!(
        format!("{out}{err}").contains("cgr-05/oc-characteristics-changed"),
        "{out}\n{err}"
    );
}

fn git_in(dir: &std::path::Path, args: &[&str], stdin: Option<&str>) -> String {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "xtask-test")
        .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
        .env("GIT_COMMITTER_NAME", "xtask-test")
        .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run git");
    if let Some(s) = stdin {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(s.as_bytes())
            .expect("write stdin");
    }
    let out = child.wait_with_output().expect("git output");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn an_unreadable_base_file_is_an_error_never_an_empty_base() {
    if scratch_git::ran_in_child() {
        return;
    }
    // A base commit whose tree lists the tolerance file but whose blob is missing (a partial clone, a damaged object
    // store). Reading it as "absent at the base" would make every entry new and skip every diff rule.
    let repo = scratch("cgr05-missing-blob");
    git_in(&repo, &["init", "-q"], None);
    let candidate = format!(
        "{EXACT}\n[gate.\"G-VV-CG0-03\"]\nsemantics = \"exact\"\nquantity  = \"violations\"\nbound     = 0\nhistory = [\n  {{ change = \"initial\", phase = \"M0\", bead = \"BD-058.01\", evidence = \"ev/record.md\" }},\n]\n"
    )
    .replace("xtask/tests/cgr_05_rules.rs", "ev/record.md");
    std::fs::create_dir_all(repo.join("ev")).expect("mkdir");
    std::fs::write(repo.join("ev/record.md"), "record\n").expect("write");
    std::fs::write(repo.join("tol.toml"), &candidate).expect("write");
    let tree = git_in(
        &repo,
        &["mktree", "--missing"],
        Some("100644 blob 1234567890abcdef1234567890abcdef12345678\ttol.toml\n"),
    );
    let commit = git_in(&repo, &["commit-tree", &tree, "-m", "base"], None);
    let gates_path = ws_root().join("crates/fchem-vv/registers/gates.txt");
    let (code, out, err) = cli(&[
        "check-tolerances",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--file",
        repo.join("tol.toml").to_str().expect("utf-8"),
        "--gates",
        gates_path.to_str().expect("utf-8"),
        "--base",
        &commit,
    ]);
    assert_eq!(code, 2, "an unreadable base is an error\n{out}\n{err}");
    assert!(err.contains("cat-file"), "{err}");
    // The same candidate against a commit without the file is a genuine new file, and passes.
    let empty = git_in(&repo, &["mktree"], Some(""));
    let none = git_in(&repo, &["commit-tree", &empty, "-m", "empty"], None);
    let (code, out, err) = cli(&[
        "check-tolerances",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--file",
        repo.join("tol.toml").to_str().expect("utf-8"),
        "--gates",
        gates_path.to_str().expect("utf-8"),
        "--base",
        &none,
    ]);
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(out.contains("new=2"), "{out}");
}

fn refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// Run the built binary with `GIT_DIR` and `GIT_WORK_TREE` set, or both cleared; an in-process run would share one
/// environment with every other test.
fn xtask_git_env(
    args: &[&str],
    git: Option<(&std::path::Path, &std::path::Path)>,
) -> (i32, String, String) {
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    if let Some((dir, tree)) = git {
        c.env("GIT_DIR", dir).env("GIT_WORK_TREE", tree);
    }
    let o = c.output().expect("run xtask");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_workspace_root_below_its_git_root_is_refused_for_a_base_rev() {
    if scratch_git::ran_in_child() {
        return;
    }
    // An exported copy of the repository under its own `target/` (the observed case): there `git ls-tree` lists only
    // the export's part of the tree, so the base file looked absent, every entry new and every diff rule skipped.
    let repo = scratch("cgr05-nested-root");
    git_in(&repo, &["init", "-q"], None);
    let text = format!(
        "{EXACT}\n[gate.\"G-VV-CG0-03\"]\nsemantics = \"exact\"\nquantity  = \"violations\"\nbound     = 0\nhistory = [\n  {{ change = \"initial\", phase = \"M0\", bead = \"BD-058.01\", evidence = \"ev/record.md\" }},\n]\n"
    )
    .replace("xtask/tests/cgr_05_rules.rs", "ev/record.md");
    let export = repo.join("target/export");
    for dir in [&repo, &export] {
        std::fs::create_dir_all(dir.join("ev")).expect("mkdir");
        std::fs::write(dir.join("ev/record.md"), "record\n").expect("write");
        std::fs::write(dir.join("tol.toml"), &text).expect("write");
    }
    git_in(&repo, &["add", "ev/record.md", "tol.toml"], None);
    git_in(&repo, &["commit", "-q", "-m", "base"], None);
    let gates_path = ws_root().join("crates/fchem-vv/registers/gates.txt");
    let (ex, file) = (
        export.to_str().expect("utf-8").to_owned(),
        export.join("tol.toml").to_str().expect("utf-8").to_owned(),
    );
    let common = [
        "check-tolerances",
        "--workspace-root",
        &ex,
        "--file",
        &file,
        "--gates",
        gates_path.to_str().expect("utf-8"),
    ];
    let with = |extra: &[&str]| -> Vec<String> {
        common
            .iter()
            .chain(extra)
            .map(|s| (*s).to_owned())
            .collect()
    };
    for extra in [&["--base", "HEAD"][..], &[][..]] {
        let args = with(extra);
        let (code, out, err) = cli(&refs(&args));
        assert_eq!(
            code, 2,
            "{extra:?}: refused, never a vacuous pass\n{out}\n{err}"
        );
        assert!(
            err.contains("is `target/export/` below its git root"),
            "{err}"
        );
    }
    // Naming the export as the work tree reads the committed file: both entries are unchanged, none new.
    let args = with(&["--base", "HEAD"]);
    let git_dir = repo.join(".git");
    let (code, out, err) = xtask_git_env(&refs(&args), Some((&git_dir, &export)));
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(out.contains("new=0, changed=0, removed=0"), "{out}");
    // The arms that read no git are unaffected by the nesting.
    let (code, out, err) = cli(&refs(&with(&["--no-base"])));
    assert_eq!(code, 0, "{out}\n{err}");
    let base_file = repo.join("tol.toml").to_str().expect("utf-8").to_owned();
    let (code, out, err) = cli(&refs(&with(&["--base-file", &base_file])));
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(out.contains("new=0, changed=0, removed=0"), "{out}");
}
