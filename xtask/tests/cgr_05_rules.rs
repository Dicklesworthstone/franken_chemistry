//! CGR-05 rule tests (BD-060.01; plan §48.13): history rows are appended and never edited, each semantics has its own
//! rule (`exact` never changes, `numerical` keeps a decade above its enclosure, `statistical` needs a new record),
//! arms are separate entries, sealed regions are never requalified in place, a TaskSpec threshold is not an entry
//! (PD-454), a thin-margin gate is not in a `live_default` battery, and the committed file passes its static rules.
//! Every case runs over injected texts; none calls git.

mod ratchet_support;

use std::collections::{BTreeMap, BTreeSet};

use ratchet_support::{cgr05, cgr05_with, fixture, gates, oc_fixtures, rules, swap, ws_text};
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
