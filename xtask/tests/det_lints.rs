//! BD-062.04: the CG5-03 libm and `powi` doctrine lint (`cargo xtask check-det-lints`; plan §48.8 CG5-03, PD-41;
//! §45.4, §45.5; ADR-107, ADR-113).
//!
//! Unit: `powi` in a cross-ISA path fails (PD-41); a non-`fs_math::det` transcendental fails; a `// det-ok:` escape
//! outside an oracle comparison fails and one inside passes; per-operation rows carve honest files out; an unresolved
//! file fails closed. Property: 200 seeded cases moving honest and planted snippets between in-scope and out-of-scope
//! crates (moving a passing file out of scope never makes it fail). Real tree: the findings are exactly the recorded
//! OPEN list. CLI: exit code by finding, one §56.0 line per crate.
//!
//! What green does NOT prove: that the determinism rows are right (CG5-01), that a resolved file holds only the
//! operations its rows name, that macro-generated or `include!`d code is clean, or that the recorded OPEN finding is
//! acceptable (it is a real PD-41 instance awaiting its owner).

mod det_support;

use std::collections::BTreeSet;
use std::time::Instant;

use det_support::{
    Rng, WOULD_BE, assert_log_valid, base_seed, cli, contract, hits, krate, lint_logged, scratch,
    write_log, write_workspace, ws_root,
};
use xtask::det_lints::{
    CrossClaim, Rule, Scope, crate_in_scope, lint_crate, load_workspace, parse_det_rows,
};
use xtask::journey::run_log::RunLine;

/// Findings on the real tree at this revision, each recorded OPEN against its owning bead: `(crate, file, rule,
/// owner)`. A new finding fails this test; so does a finding that disappears (the list must then shrink with it).
const OPEN_FINDINGS: &[(&str, &str, Rule, &str)] = &[];

#[test]
fn real_tree_findings_are_exactly_the_recorded_open_list() {
    let inputs = load_workspace(&ws_root()).expect("load the workspace");
    assert!(
        inputs.iter().any(|c| c.name == "xtask") && inputs.len() > 10,
        "the walk found {} crate(s)",
        inputs.len()
    );
    let mut lines = Vec::new();
    let mut seen = BTreeSet::new();
    let mut in_scope = 0;
    for c in &inputs {
        let v = lint_logged(c, &mut lines);
        in_scope += usize::from(v.in_scope);
        for f in &v.findings {
            println!("real-tree finding: {f}");
            seen.insert((f.krate.clone(), f.file.clone(), f.rule));
        }
    }
    let open: BTreeSet<(String, String, Rule)> = OPEN_FINDINGS
        .iter()
        .map(|(k, f, r, _)| ((*k).to_owned(), (*f).to_owned(), *r))
        .collect();
    for (k, f, r, owner) in OPEN_FINDINGS {
        println!("OPEN: [{}] {k}/{f}, owner {owner}", r.code());
    }
    write_log("bd062_04_real_tree.jsonl", &lines);
    assert!(in_scope > 0, "no crate is in CG5-03's scope");
    assert_eq!(
        seen, open,
        "real-tree CG5-03 findings differ from the recorded OPEN list"
    );
}

#[test]
fn pd41_powi_in_a_would_be_cross_isa_path_fails_and_fs_math_det_powi_passes() {
    let rows = contract(&[("`kinetics::scale`", WOULD_BE)]);
    let planted = krate(
        "fchem-demo",
        Some(rows.clone()),
        &[(
            "src/kinetics.rs",
            "pub fn scale(f: f64, n: i32) -> f64 {\n    f.powi(n)\n}\n",
        )],
    );
    let honest = krate(
        "fchem-demo",
        Some(rows),
        &[(
            "src/kinetics.rs",
            "pub fn scale(f: f64, n: i32) -> f64 {\n    fs_math::det::powi(f, n)\n}\n",
        )],
    );
    let mut lines = Vec::new();
    let p = lint_logged(&planted, &mut lines);
    let h = lint_logged(&honest, &mut lines);
    write_log("bd062_04_pd41.jsonl", &lines);
    assert_eq!(
        hits(&p),
        vec![("src/kinetics.rs".to_owned(), 2, Rule::Powi)]
    );
    assert!(h.is_ok() && h.in_scope, "{:?}", h.findings);
    assert!(lines[0].contains("\"outcome\":\"FAIL\"") && lines[1].contains("\"outcome\":\"PASS\""));
    assert!(
        lines[0].contains("\"refusal\":null"),
        "a lint failure carries no refusal code (§29.6)"
    );
}

#[test]
fn a_platform_transcendental_fails_and_fs_math_det_passes() {
    let rows = contract(&[("`thermo::gibbs`", "`cross-isa`")]);
    for (snippet, method) in [
        ("x.ln()", Some("ln")),
        ("x.exp_m1()", Some("exp_m1")),
        ("f64::exp(x)", Some("exp")),
        ("x.atan2(y)", Some("atan2")),
        ("x.powf(y)", Some("powf")),
        ("fs_math::det::ln(x)", None),
        ("det::exp(x)", None),
        ("x.sqrt() + x.abs() + x.mul_add(y, 1.0)", None),
    ] {
        let src = format!("pub fn gibbs(x: f64, y: f64) -> f64 {{\n    {snippet}\n}}\n");
        let v = lint_crate(&krate(
            "fchem-demo",
            Some(rows.clone()),
            &[("src/thermo.rs", &src)],
        ));
        match method {
            Some(m) => {
                assert_eq!(
                    hits(&v),
                    vec![("src/thermo.rs".to_owned(), 2, Rule::Libm)],
                    "{snippet}"
                );
                assert!(
                    v.findings[0].detail.contains(&format!("`{m}`")),
                    "{}",
                    v.findings[0]
                );
            }
            None => assert!(v.is_ok(), "{snippet}: {:?}", v.findings),
        }
    }
}

#[test]
fn comments_strings_and_doc_examples_never_fire() {
    let rows = contract(&[("`exact::sum`", WOULD_BE)]);
    let src = "//! `x.powi(2)` in a doc comment\n/// x.ln()\npub fn sum(a: f64) -> f64 {\n    // a.powi(2)\n    \
               let _s = \"a.ln() and a.powi(3)\";\n    let _r = r#\"a.exp()\"#;\n    /* a.sin() /* nested a.cos() */ */\n    \
               a + 1.0\n}\n";
    let v = lint_crate(&krate("fchem-demo", Some(rows), &[("src/exact.rs", src)]));
    assert!(v.in_scope && v.is_ok(), "{:?}", v.findings);
}

#[test]
fn det_ok_escapes_count_only_inside_oracle_comparisons() {
    let rows = contract(&[("`exact::sum`", WOULD_BE)]);
    // Outside an oracle comparison: the escape is itself a finding and clears nothing.
    let outside = "pub fn sum(a: f64) -> f64 {\n    // det-ok: compared against the exact value\n    a.ln()\n}\n";
    let v = lint_crate(&krate(
        "fchem-demo",
        Some(rows.clone()),
        &[("src/exact.rs", outside)],
    ));
    assert_eq!(
        hits(&v),
        vec![
            ("src/exact.rs".to_owned(), 2, Rule::EscapeOutsideOracle),
            ("src/exact.rs".to_owned(), 3, Rule::Libm),
        ]
    );
    // Inside a `#[cfg(test)] mod oracle…` block: honoured on the same or the preceding line.
    let inside = "pub fn sum(a: f64) -> f64 {\n    a + 1.0\n}\n\n#[cfg(test)]\nmod oracle_ln {\n    #[test]\n    \
                  fn agrees() {\n        // det-ok: oracle comparison against platform ln\n        let o = 2.0f64.ln();\n        \
                  let p = 3.0f64.powi(2); // det-ok: oracle comparison against powi\n        assert!(o < p);\n    }\n}\n";
    let v = lint_crate(&krate(
        "fchem-demo",
        Some(rows.clone()),
        &[("src/exact.rs", inside)],
    ));
    assert!(v.is_ok(), "{:?}", v.findings);
    // The same block named otherwise is not an oracle comparison.
    let not_oracle = inside.replace("mod oracle_ln", "mod checks");
    let v = lint_crate(&krate(
        "fchem-demo",
        Some(rows.clone()),
        &[("src/exact.rs", &not_oracle)],
    ));
    let rules: BTreeSet<Rule> = v.findings.iter().map(|f| f.rule).collect();
    assert_eq!(
        rules,
        BTreeSet::from([Rule::EscapeOutsideOracle, Rule::Libm, Rule::Powi])
    );
    // Under tests/oracles/ an escape passes; under any other tests/ file it fails (tests are scanned for escapes only).
    let t =
        "#[test]\nfn o() {\n    // det-ok: oracle comparison\n    assert!(2.0f64.ln() > 0.0);\n}\n";
    let v = lint_crate(&krate(
        "fchem-demo",
        Some(rows.clone()),
        &[
            ("src/exact.rs", "pub fn sum(a: f64) -> f64 { a }\n"),
            ("tests/oracles/ln.rs", t),
        ],
    ));
    assert!(v.is_ok(), "{:?}", v.findings);
    let v = lint_crate(&krate(
        "fchem-demo",
        Some(rows),
        &[
            ("src/exact.rs", "pub fn sum(a: f64) -> f64 { a }\n"),
            ("tests/ln.rs", t),
        ],
    ));
    assert_eq!(
        hits(&v),
        vec![("tests/ln.rs".to_owned(), 3, Rule::EscapeOutsideOracle)]
    );
}

#[test]
fn per_operation_rows_carve_out_honest_files_and_unresolved_files_fail_closed() {
    let rows = contract(&[
        ("`exact::sum`", WOULD_BE),
        ("`approx::fit` (platform `ln`)", "same-isa (platform `ln`)"),
        ("`clock::stamp`", "one-host (wall clock)"),
        ("`Fitter::run`", "same-isa"),
    ]);
    let files = [
        (
            "src/lib.rs",
            "pub mod approx;\npub mod clock;\npub mod exact;\npub mod fitter;\npub mod other;\n",
        ),
        ("src/exact.rs", "pub fn sum(a: f64) -> f64 { a + 1.0 }\n"),
        (
            "src/approx.rs",
            "pub fn fit(a: f64) -> f64 {\n    a.ln() + a.powi(2)\n}\n",
        ),
        (
            "src/clock.rs",
            "pub fn stamp(a: f64) -> f64 {\n    a.ln() + a.powi(2)\n}\n",
        ),
        (
            "src/fitter.rs",
            "pub struct Fitter;\nimpl Fitter {\n    pub fn run(a: f64) -> f64 { a.exp() }\n}\n",
        ),
        (
            "src/other.rs",
            "pub fn helper(a: f64) -> f64 {\n    a.tanh()\n}\n",
        ),
        ("build.rs", "fn main() {\n    let _ = 2.0f64.powi(2);\n}\n"),
    ];
    let v = lint_crate(&krate("fchem-demo", Some(rows), &files));
    assert_eq!(
        hits(&v),
        vec![
            ("build.rs".to_owned(), 2, Rule::Powi),
            // same-isa is a deterministic path: powi fails there; platform ln is the row's declared semantics.
            ("src/approx.rs".to_owned(), 2, Rule::Powi),
            // An unresolved file is a would-be cross-ISA path (fail-closed).
            ("src/other.rs".to_owned(), 2, Rule::Libm),
        ]
    );
    let s = &v.scopes;
    assert!(s["src/exact.rs"].libm && s["src/exact.rs"].powi);
    assert!(!s["src/approx.rs"].libm && s["src/approx.rs"].powi);
    assert!(!s["src/clock.rs"].libm && !s["src/clock.rs"].powi);
    assert!(!s["src/fitter.rs"].libm, "resolved by the type it defines");
}

#[test]
fn a_crate_without_a_cross_isa_or_would_be_row_is_outside_the_lint() {
    let src =
        "pub fn f(a: f64) -> f64 {\n    // det-ok: no oracle here\n    a.ln() + a.powi(2)\n}\n";
    for c in [
        Some(contract(&[
            ("`f`", "same-isa (platform `ln`)"),
            ("`g`", "`one-host`"),
        ])),
        Some("# no determinism section\n".to_owned()),
        None,
    ] {
        let mut lines = Vec::new();
        let v = lint_logged(&krate("fchem-demo", c, &[("src/lib.rs", src)]), &mut lines);
        assert!(!v.in_scope && v.is_ok(), "{:?}", v.findings);
        assert!(
            lines[0].contains("\"outcome\":\"PENDING\"")
                && lines[0].contains("\"disposition\":\"NotApplicable\""),
            "an out-of-scope crate is never logged PASS: {}",
            lines[0]
        );
    }
}

#[test]
fn rows_classify_claimed_would_be_and_honest() {
    let branch = "# c\n\n## Determinism class\n\nSingle-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): each \
                  `cross-isa` in this table is a would-be claim and fails closed to `same-isa` (`DeterministicPerIsa`).\n\n\
                  | Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |\n\
                  |---|---|---|---|---|---|\n| `a` | ExactValue | Proof | `cross-isa` | none | x |\n\
                  | `b` | ExactValue | Proof | same-isa | none | x |\n";
    let rows = parse_det_rows(branch);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].declared, rows[0].cross),
        (Some(Scope::CrossIsa), CrossClaim::WouldBe)
    );
    assert_eq!(
        (rows[1].declared, rows[1].cross),
        (Some(Scope::SameIsa), CrossClaim::None)
    );
    let plain = contract(&[
        ("`a`", "`cross-isa`"),
        ("`b`", WOULD_BE),
        (
            "`c`",
            "same-isa (cross-isa declared; fails closed to same-isa until OPEN-SUB-102)",
        ),
        ("`d`", "none; `cross-isa` for the derivation"),
        ("`e`", "as fs-evidence declares"),
        ("`f`", "one-host"),
    ]);
    let got: Vec<(Option<Scope>, CrossClaim)> = parse_det_rows(&plain)
        .iter()
        .map(|r| (r.declared, r.cross))
        .collect();
    assert_eq!(
        got,
        vec![
            (Some(Scope::CrossIsa), CrossClaim::Claimed),
            (Some(Scope::CrossIsa), CrossClaim::WouldBe),
            (Some(Scope::SameIsa), CrossClaim::WouldBe),
            (Some(Scope::None), CrossClaim::Claimed),
            (None, CrossClaim::None),
            (Some(Scope::OneHost), CrossClaim::None),
        ]
    );
    assert!(crate_in_scope(&parse_det_rows(&plain)));
    // Prose scoped to some rows (fchem-registry's BD-055 note) never covers the table: only the marker does.
    let scoped = branch.replacen(
        "Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102)",
        "The two BD-055 rows (OPEN-SUB-102)",
        1,
    );
    assert_ne!(scoped, branch);
    assert_eq!(parse_det_rows(&scoped)[0].cross, CrossClaim::Claimed);
}

/// A placement of one snippet: which row (if any) its file resolves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Claimed,
    WouldBe,
    SameIsa,
    OneHost,
    NoneScope,
    Unresolved,
}

const ROW_KINDS: [RowKind; 6] = [
    RowKind::Claimed,
    RowKind::WouldBe,
    RowKind::SameIsa,
    RowKind::OneHost,
    RowKind::NoneScope,
    RowKind::Unresolved,
];

/// `(code, the rule it plants, if any)`. Honest snippets plant nothing.
const SNIPPETS: &[(&str, Option<Rule>)] = &[
    ("let y = x.powi(3);", Some(Rule::Powi)),
    ("let y = f64::powi(x, 2);", Some(Rule::Powi)),
    ("let y = x.ln();", Some(Rule::Libm)),
    ("let y = f64::exp(x);", Some(Rule::Libm)),
    ("let y = x.sin_cos().0;", Some(Rule::Libm)),
    (
        "let y = x; // det-ok: not an oracle comparison",
        Some(Rule::EscapeOutsideOracle),
    ),
    ("let y = fs_math::det::ln(x);", None),
    ("let y = fs_math::det::powi(x, 3);", None),
    ("let y = x.sqrt(); // x.powi(2) in a comment", None),
    ("let y = \"x.ln()\".len() as f64;", None),
    ("let y = x * x;", None),
];

fn expect(kind: RowKind, in_scope: bool, rule: Option<Rule>) -> Option<Rule> {
    let rule = rule?;
    if !in_scope {
        return None;
    }
    let (libm, powi) = match kind {
        RowKind::Claimed | RowKind::WouldBe | RowKind::Unresolved => (true, true),
        RowKind::SameIsa => (false, true),
        RowKind::OneHost | RowKind::NoneScope => (false, false),
    };
    match rule {
        Rule::Powi if powi => Some(rule),
        Rule::Libm if libm => Some(rule),
        Rule::EscapeOutsideOracle => Some(rule),
        _ => None,
    }
}

fn cell(kind: RowKind) -> &'static str {
    match kind {
        RowKind::Claimed => "`cross-isa`",
        RowKind::WouldBe => WOULD_BE,
        RowKind::SameIsa => "same-isa",
        RowKind::OneHost => "one-host",
        RowKind::NoneScope => "none",
        RowKind::Unresolved => unreachable!("an unresolved file has no row"),
    }
}

/// Property and metamorphic (200 seeded cases): each case draws 1-4 files, each with a row kind and a snippet; the
/// lint's findings equal the model's, and moving every file into a crate outside the lint's scope (its cross rows
/// declared `same-isa` honestly) never fails.
#[test]
fn seeded_snippets_moved_between_in_and_out_of_scope_crates_match_the_model() {
    let seed0 = base_seed();
    let mut lines = Vec::new();
    for case in 0..200u64 {
        let seed = seed0.wrapping_add(case);
        let mut rng = Rng(seed);
        let n = 1 + rng.below(4);
        let mut rows = Vec::new();
        let mut files = vec![("src/lib.rs".to_owned(), String::new())];
        let mut want = BTreeSet::new();
        let mut kinds = Vec::new();
        for i in 0..n {
            let kind = ROW_KINDS[rng.below(ROW_KINDS.len())];
            let (code, rule) = SNIPPETS[rng.below(SNIPPETS.len())];
            kinds.push((kind, rule));
            files[0].1.push_str(&format!("pub mod m{i};\n"));
            files.push((
                format!("src/m{i}.rs"),
                format!("pub fn op_{i}(x: f64) -> f64 {{\n    {code}\n    y\n}}\n"),
            ));
            if kind != RowKind::Unresolved {
                rows.push((format!("`m{i}::op_{i}`"), cell(kind)));
            }
        }
        // Always one would-be row so the crate is in scope; its file is honest.
        rows.push(("`anchor::exact`".to_owned(), WOULD_BE));
        files[0].1.push_str("pub mod anchor;\n");
        files.push((
            "src/anchor.rs".to_owned(),
            "pub fn exact(x: f64) -> f64 { x }\n".to_owned(),
        ));
        for (i, (kind, rule)) in kinds.iter().enumerate() {
            if let Some(r) = expect(*kind, true, *rule) {
                want.insert((format!("src/m{i}.rs"), r));
            }
        }
        let row_refs: Vec<(&str, &str)> = rows.iter().map(|(o, c)| (o.as_str(), *c)).collect();
        let file_refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        let started = Instant::now();
        let v = lint_crate(&krate("fchem-prop", Some(contract(&row_refs)), &file_refs));
        let got: BTreeSet<(String, Rule)> = v
            .findings
            .iter()
            .map(|f| (f.file.clone(), f.rule))
            .collect();
        // Out of scope: the same files under rows that claim nothing at cross-isa.
        let honest_rows: Vec<(&str, &str)> = rows
            .iter()
            .map(|(o, _)| (o.as_str(), "same-isa (platform libm)"))
            .collect();
        let moved = lint_crate(&krate(
            "fchem-prop-out",
            Some(contract(&honest_rows)),
            &file_refs,
        ));
        let ok = got == want && v.in_scope && !moved.in_scope && moved.is_ok();
        lines.push(
            RunLine::check("BD-062.04", format!("cg5-03/property/{case}"), started)
                .input("seed", format!("seed:{seed}"))
                .outcome(if ok { "PASS" } else { "FAIL" })
                .render()
                .unwrap_or_else(|e| panic!("log line: {e}")),
        );
        assert!(
            ok,
            "seed {seed} (case {case}): kinds {kinds:?}\n want {want:?}\n got {got:?}\n moved {:?}",
            moved.findings
        );
        // The verdict is a function of the files, not their order.
        let mut rev = file_refs.clone();
        rev.reverse();
        let again = lint_crate(&krate("fchem-prop", Some(contract(&row_refs)), &rev));
        assert_eq!(
            again.findings, v.findings,
            "seed {seed}: order-dependent verdict"
        );
    }
    write_log("bd062_04_property.jsonl", &lines);
}

#[test]
fn cli_exits_by_finding_and_writes_one_valid_line_per_crate() {
    let rows = contract(&[("`kinetics::scale`", WOULD_BE)]);
    let bad = krate(
        "fchem-planted",
        Some(rows.clone()),
        &[(
            "src/kinetics.rs",
            "pub fn scale(f: f64, n: i32) -> f64 {\n    f.powi(n)\n}\n",
        )],
    );
    let good = krate(
        "fchem-honest",
        Some(rows),
        &[(
            "src/kinetics.rs",
            "pub fn scale(f: f64, n: i32) -> f64 {\n    fs_math::det::powi(f, n)\n}\n",
        )],
    );
    let out_of_scope = krate(
        "fchem-other",
        Some(contract(&[("`kinetics::scale`", "same-isa")])),
        &[(
            "src/kinetics.rs",
            "pub fn scale(f: f64) -> f64 {\n    f.ln()\n}\n",
        )],
    );
    for (name, crates, want) in [
        ("planted", vec![bad, out_of_scope.clone()], 1),
        ("honest", vec![good, out_of_scope], 0),
    ] {
        let root = scratch(name);
        write_workspace(&root, &crates);
        let log = root.join("cg5_03.jsonl");
        let (code, out, err) = cli(&[
            "check-det-lints",
            "--workspace-root",
            root.to_str().expect("utf-8"),
            "--log",
            log.to_str().expect("utf-8"),
        ]);
        assert_eq!(code, want, "{name}\n{out}\n{err}");
        assert_log_valid(&log, name);
        let text = std::fs::read_to_string(&log).expect("log");
        assert_eq!(text.lines().count(), 2, "one line per crate");
        if want == 1 {
            assert!(err.contains("fchem-planted/src/kinetics.rs:2"), "{err}");
            assert!(text.contains("\"outcome\":\"FAIL\""));
        } else {
            assert!(out.contains("PASS fchem-honest"), "{out}");
        }
        assert!(
            text.contains("\"stage\":\"cg5-03/fchem-other\"")
                && text.contains("\"outcome\":\"PENDING\"")
        );
        assert!(
            !text.contains("\"refusal\":\""),
            "lint failures carry refusal null"
        );
    }
    let (code, out, _) = cli(&["check-det-lints", "--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("check-det-lints"));
    let (code, _, err) = cli(&["check-det-lints", "--bogus"]);
    assert_eq!(code, 2, "{err}");
}
