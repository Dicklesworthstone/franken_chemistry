//! CGR-08 rule tests (BD-060.04; plan §48.10 G-VV-CGR-08, §56.0 rule 1, §51.1 KILL-VV-05): closed beads cite specific
//! evidence, closed bug beads cite a regression test or a disposition, dispositions record their family, pre-fix
//! revision, detection stage and replay receipt or exception, per-family counts are published and kept current.
//! Property: over at least 256 seeded tracker logs, a bead fails exactly when its reason is generic or shared, and a
//! duplicated reason fails both beads. Every case reads synthetic JSONL; the real tracker is never written.

mod ratchet_support;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use ratchet_support::{Rng, case_line, fixture, gates, js, write_log};
use xtask::ratchet::closures::{
    ClosureInput, ClosureVerdict, Disposition, Issue, check_closures, cited_dispositions,
    cited_evidence, family, parse_dispositions, parse_issues,
};

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn issue(id: &str, typ: &str, status: &str, reason: Option<&str>) -> Issue {
    Issue {
        id: id.to_owned(),
        issue_type: typ.to_owned(),
        status: status.to_owned(),
        close_reason: reason.map(str::to_owned),
    }
}

fn run(issues: &[Issue], disp: Option<&[Disposition]>) -> ClosureVerdict {
    let g = gates();
    let first = check_closures(&ClosureInput {
        issues,
        dispositions: disp,
        dispositions_digest: None,
        gates: &g,
        published_counts: None,
    });
    let counts = first.counts_json();
    check_closures(&ClosureInput {
        issues,
        dispositions: disp,
        dispositions_digest: None,
        gates: &g,
        published_counts: Some(&counts),
    })
}

fn rules_on(v: &ClosureVerdict, id: &str) -> BTreeSet<&'static str> {
    v.about(id).map(|f| f.rule).collect()
}

fn disp(id: &str) -> Disposition {
    Disposition {
        id: id.to_owned(),
        bead: None,
        in_scope: Some("yes".to_owned()),
        gate_family: Some("G-VV-CG0".to_owned()),
        pre_fix_rev: Some("c".repeat(40)),
        detection_stage: Some("ci-gate".to_owned()),
        detected_by: Some("G-VV-CG0-05".to_owned()),
        replay_receipt: Some(format!("b3:{H}")),
        exception: None,
    }
}

#[test]
fn evidence_kinds_and_families_are_read_from_the_reason_text() {
    let ev = |s: &str| cited_evidence(s).into_iter().collect::<Vec<_>>();
    assert_eq!(ev("see crates/fchem-vv/tests/registry.rs"), vec!["test"]);
    assert_eq!(
        ev("guarded by fchem_vv::planted.rs::pairs_resolve"),
        vec!["test"]
    );
    assert_eq!(
        ev("record docs/delivery/G-VV-CGR-08.md"),
        vec!["gate-record"]
    );
    assert_eq!(ev("per ADR-006."), vec!["adr"]);
    assert_eq!(ev("log b3:1a2b3c4d"), vec!["receipt-hash"]);
    assert_eq!(ev("BLAKE3 1a2b3c4d9f9f"), vec!["receipt-hash"]);
    assert_eq!(ev(&format!("digest {H}")), vec!["receipt-hash"]);
    assert!(ev("Done; all tests pass.").is_empty());
    // The bare record directory names no record.
    assert!(ev("Closed; record in docs/delivery/ later.").is_empty());
    assert!(ev("see `docs/delivery/`").is_empty());
    assert_eq!(
        ev("evidence docs/delivery/BD-003.05/: log.jsonl"),
        vec!["gate-record"]
    );
    assert!(ev("ADR pending; b3:xyz").is_empty());
    assert_eq!(
        cited_dispositions("see DISP-0007, DISP-x and (DISP-12)"),
        vec!["DISP-0007", "DISP-12"]
    );
    assert_eq!(family("G-VV-CG0-05"), "G-VV-CG0");
    assert_eq!(family("G-RUNG-13"), "G-RUNG");
}

#[test]
fn a_generic_or_missing_close_reason_fails_and_open_beads_are_ignored() {
    let issues = [
        issue("a", "task", "closed", Some("Done.")),
        issue("b", "task", "closed", None),
        issue(
            "c",
            "task",
            "closed",
            Some("lands xtask/tests/cgr_08_rules.rs"),
        ),
        issue("d", "task", "open", None),
    ];
    let v = run(&issues, None);
    assert_eq!(rules_on(&v, "a"), BTreeSet::from(["cgr-08/generic-reason"]));
    assert_eq!(rules_on(&v, "b"), BTreeSet::from(["cgr-08/generic-reason"]));
    assert!(rules_on(&v, "c").is_empty());
    assert!(v.checked.iter().all(|c| c.id != "d"));
}

#[test]
fn a_shared_close_reason_fails_every_bead_that_shares_it() {
    let r = "lands xtask/tests/cgr_08_rules.rs";
    let issues = [
        issue("a", "task", "closed", Some(r)),
        issue(
            "b",
            "task",
            "closed",
            Some("lands   xtask/tests/cgr_08_rules.rs "),
        ),
        issue("c", "task", "closed", Some("lands xtask/tests/cgr_08.rs")),
    ];
    let v = run(&issues, None);
    assert_eq!(rules_on(&v, "a"), BTreeSet::from(["cgr-08/shared-reason"]));
    assert_eq!(rules_on(&v, "b"), BTreeSet::from(["cgr-08/shared-reason"]));
    assert!(rules_on(&v, "c").is_empty());
}

#[test]
fn python_bug_citations_require_a_delivery_test_class_and_method() {
    for citation in [
        "docs/delivery/test_evidence_fixtures.py::Analysis::test_postseal_order_includes_offset_and_nanoseconds",
        "docs/delivery/BD-554/test_joint.py::JointTests::test_recompute_selected_group_at_actual_draw_not_interval",
    ] {
        let reason = format!("Regression covered by `{citation}`.");
        let result = run(&[issue("py", "bug", "closed", Some(&reason))], None);
        assert!(rules_on(&result, "py").is_empty(), "{citation}");
    }
    for citation in [
        "docs/delivery/test_joint.py",
        "docs/delivery/test_joint.py::test_draw",
        "docs/delivery/test_joint.py::::test_draw",
        "docs/delivery/test_joint.py::JointTests::run",
        "docs/delivery/test_joint.py::JointTests::test_",
        "docs/delivery/test_joint.py::JointTests::test_draw::more",
        "docs/delivery/test_joint.py.txt::JointTests::test_draw",
        "docs/delivery/joint.py::JointTests::test_draw",
        "docs/delivery/../test_joint.py::JointTests::test_draw",
        "docs/delivery//test_joint.py::JointTests::test_draw",
        "/tmp/test_joint.py::JointTests::test_draw",
    ] {
        let result = run(&[issue("py", "bug", "closed", Some(citation))], None);
        assert!(
            rules_on(&result, "py").contains("cgr-08/bug-no-citation"),
            "{citation}"
        );
    }
}

#[test]
fn checker_and_site_tests_are_citable_and_their_lookalikes_are_not() {
    for citation in [
        "planning/tools/test_check_web_gates.py::WebGates::test_full_diagnostic_is_retained_separately",
        "web/src/contact.test.ts",
        "web/src/figures/console.test.ts",
        "web/browser/notebook.test.ts",
    ] {
        let reason = format!("Regression covered by `{citation}`.");
        let result = run(&[issue("b", "bug", "closed", Some(&reason))], None);
        assert!(rules_on(&result, "b").is_empty(), "{citation}");
    }
    for citation in [
        "planning/tools/test_check_web_gates.py",
        "planning/tools/check_web_gates.py::WebGates::test_x",
        "planning/test_x.py::WebGates::test_x",
        "contact.test.ts",
        "web/src/contact.ts",
        "web/src/.test.ts",
        "web/src/../contact.test.ts",
        "web/src//contact.test.ts",
        "web/contact.test.ts",
        "web/out/contact.test.ts",
        "web/src/contact.test.ts.map",
        "web/src/smoke.ts",
    ] {
        let result = run(&[issue("b", "bug", "closed", Some(citation))], None);
        assert!(
            rules_on(&result, "b").contains("cgr-08/bug-no-citation"),
            "{citation}"
        );
    }
}

#[test]
fn a_closed_bug_cites_a_regression_test_or_a_disposition() {
    let d = [disp("DISP-0001")];
    let issues = [
        issue(
            "t",
            "bug",
            "closed",
            Some("fixed; xtask/tests/cgr_08_rules.rs::a_closed_bug guards it"),
        ),
        issue("d", "bug", "closed", Some("caught pre-merge; DISP-0001")),
        issue(
            "r",
            "bug",
            "closed",
            Some("fixed; record docs/delivery/G-VV-CGR-08.md"),
        ),
        issue(
            "u",
            "bug",
            "closed",
            Some("fixed; DISP-0099 and docs/delivery/G-VV-CGR-08.md"),
        ),
    ];
    let v = run(&issues, Some(&d));
    assert!(rules_on(&v, "t").is_empty());
    assert!(rules_on(&v, "d").is_empty());
    assert_eq!(
        rules_on(&v, "r"),
        BTreeSet::from(["cgr-08/bug-no-citation"])
    );
    assert_eq!(
        rules_on(&v, "u"),
        BTreeSet::from(["cgr-08/bug-no-citation", "cgr-08/disposition-unresolved"])
    );
}

#[test]
fn a_disposition_records_family_revision_stage_and_receipt_or_exception() {
    let mut cases: Vec<(Disposition, &str)> = Vec::new();
    let mut d = disp("DISP-0010");
    d.gate_family = None;
    cases.push((d, "cgr-08/disposition-no-family"));
    let mut d = disp("DISP-0011");
    d.gate_family = Some("G-NOPE".to_owned());
    d.detected_by = None;
    d.detection_stage = Some("review".to_owned());
    cases.push((d, "cgr-08/disposition-no-family"));
    let mut d = disp("DISP-0012");
    d.pre_fix_rev = Some("HEAD~1".to_owned());
    cases.push((d, "cgr-08/disposition-no-pre-fix-rev"));
    let mut d = disp("DISP-0013");
    d.detection_stage = Some("ci".to_owned());
    cases.push((d, "cgr-08/disposition-no-stage"));
    let mut d = disp("DISP-0014");
    d.detected_by = Some("G-RUNG-13".to_owned());
    cases.push((d, "cgr-08/catch-misattributed"));
    let mut d = disp("DISP-0015");
    d.replay_receipt = None;
    cases.push((d, "cgr-08/disposition-no-replay-receipt"));
    let mut d = disp("DISP-0016");
    d.exception = Some("harness predates the revision".to_owned());
    cases.push((d, "cgr-08/disposition-malformed"));
    let mut d = disp("DISP-0017");
    d.replay_receipt = Some("b3:ABC".to_owned());
    cases.push((d, "cgr-08/disposition-no-replay-receipt"));
    let mut d = disp("DISP-0018");
    d.bead = Some("fx-missing".to_owned());
    cases.push((d, "cgr-08/disposition-bead-unknown"));
    let mut d = disp("bad-id");
    d.in_scope = Some("maybe".to_owned());
    cases.push((d, "cgr-08/disposition-malformed"));
    for (d, rule) in cases {
        let id = d.id.clone();
        let v = run(&[], Some(&[d]));
        assert_eq!(rules_on(&v, &id), BTreeSet::from([rule]), "{id}");
    }
    let mut ex = disp("DISP-0020");
    ex.replay_receipt = None;
    ex.exception = Some("pre-fix revision predates the replay harness".to_owned());
    let mut out = disp("DISP-0021");
    out.in_scope = Some("no".to_owned());
    out.gate_family = None;
    let v = run(&[], Some(&[ex, out]));
    assert!(v.is_ok(), "{:?}", v.findings().collect::<Vec<_>>());
    assert!(
        v.counts.values().all(|c| c.eligible_incidents == 0),
        "neither an exception nor out-of-scope counts"
    );
}

#[test]
fn per_family_counts_are_published_and_kept_current() {
    let mut review = disp("DISP-0002");
    review.gate_family = Some("G-RUNG".to_owned());
    review.detection_stage = Some("review".to_owned());
    review.detected_by = None;
    let d = [disp("DISP-0001"), review];
    let v = run(&[], Some(&d));
    assert!(v.is_ok());
    assert_eq!(
        (
            v.counts["G-VV-CG0"].eligible_incidents,
            v.counts["G-VV-CG0"].attributed_catches
        ),
        (1, 1)
    );
    assert_eq!(
        (
            v.counts["G-RUNG"].eligible_incidents,
            v.counts["G-RUNG"].attributed_catches
        ),
        (1, 0)
    );
    let json = v.counts_json();
    assert!(json.contains("\"eligible_incidents_total\": 2,"));
    assert!(json.contains("\"attributed_catches_total\": 1,"));
    let g = gates();
    let stale = check_closures(&ClosureInput {
        issues: &[],
        dispositions: Some(&d[..1]),
        dispositions_digest: None,
        gates: &g,
        published_counts: Some(&json),
    });
    assert!(stale.has_rule("cgr-08/counts-stale"));
    let unpublished = check_closures(&ClosureInput {
        issues: &[],
        dispositions: None,
        dispositions_digest: None,
        gates: &g,
        published_counts: None,
    });
    assert!(unpublished.has_rule("cgr-08/counts-unpublished"));
    let families: BTreeSet<&str> = g.iter().map(|x| family(x)).collect();
    assert_eq!(
        unpublished
            .counts
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        families
    );
}

#[test]
fn the_tracker_and_disposition_readers_refuse_malformed_input() {
    let issues = parse_issues(&fixture("cgr08_issues_honest.jsonl")).expect("issues");
    assert_eq!(issues.len(), 6);
    assert!(parse_issues("{\"id\":\"x\"}\n").is_err());
    assert!(parse_issues("not json\n").is_err());
    let d = parse_dispositions(&fixture("cgr08_dispositions.json")).expect("dispositions");
    assert_eq!(d.len(), 4);
    assert!(parse_dispositions("{\"schema\":\"other\",\"dispositions\":[]}").is_err());
    assert!(
        parse_dispositions("{\"schema\":\"franken-chemistry-defect-dispositions-v1\",\"dispositions\":[{\"id\":\"DISP-1\",\"colour\":\"x\"}]}")
            .is_err()
    );
    assert!(
        parse_dispositions("{\"schema\":\"franken-chemistry-defect-dispositions-v1\",\"dispositions\":[{\"id\":\"DISP-1\",\"in_scope\":true}]}")
            .is_err()
    );
}

const GENERIC: [&str; 6] = [
    "Done.",
    "Implemented as specified; all tests pass.",
    "Closed after review",
    "fixed",
    "Work complete, see PR",
    "",
];

#[test]
fn a_bead_fails_exactly_when_its_reason_is_generic_or_shared() {
    let mut rng = Rng(0x0BD0_6004);
    let mut lines = Vec::new();
    let cases = 272;
    let mut duplicated = 0;
    for case in 0..cases {
        let seed = rng.next();
        let mut r = Rng(seed);
        let started = Instant::now();
        let n = 2 + usize::try_from(r.below(9)).expect("fits");
        let mut issues = Vec::new();
        let mut expect: BTreeMap<String, bool> = BTreeMap::new();
        for i in 0..n {
            let id = format!("gen-{case}-{i}");
            let status = if r.below(5) == 0 { "open" } else { "closed" };
            let generic = r.below(3) == 0;
            let reason = if generic {
                (*r.pick(&GENERIC)).to_owned()
            } else {
                match r.below(4) {
                    0 => format!(
                        "{id}: xtask/tests/gen_{i}.rs::case_{} passes",
                        r.below(1000)
                    ),
                    1 => format!("{id}: record docs/delivery/GEN-{i}.md"),
                    2 => format!("{id}: per ADR-{:03}", 1 + r.below(20)),
                    _ => format!("{id}: receipt b3:{:016x}", r.next()),
                }
            };
            issues.push(issue(&id, "task", status, Some(&reason)));
            if status == "closed" {
                expect.insert(id, !generic);
            }
        }
        let closed: Vec<usize> = (0..n).filter(|&i| issues[i].status == "closed").collect();
        if closed.len() >= 2 && r.below(2) == 0 {
            let a = closed[0];
            let b = closed[1 + usize::try_from(r.below(closed.len() as u64 - 1)).expect("fits")];
            let shared = format!("shared: xtask/tests/gen_{case}.rs passes");
            issues[a].close_reason = Some(shared.clone());
            issues[b].close_reason = Some(shared);
            expect.insert(issues[a].id.clone(), false);
            expect.insert(issues[b].id.clone(), false);
            duplicated += 1;
        }
        // Two generic reasons that happen to coincide are also shared; the oracle already fails both.
        let v = run(&issues, None);
        for (id, ok) in &expect {
            let got = rules_on(&v, id).is_empty();
            assert_eq!(
                got,
                *ok,
                "case {case} seed {seed:#x}: bead {id} expected ok={ok}, rules {:?}",
                rules_on(&v, id)
            );
        }
        let log: String = issues
            .iter()
            .map(|i| {
                format!(
                    "{}\t{}\t{}\n",
                    i.id,
                    i.status,
                    i.close_reason.as_deref().unwrap_or("")
                )
            })
            .collect();
        lines.push(case_line(
            "BD-060.04",
            &format!("cgr-08/property/{case}"),
            started,
            v.is_ok(),
            &[
                ("seed", &seed.to_le_bytes()),
                ("tracker_log", log.as_bytes()),
            ],
            &[
                ("seed", seed.to_string()),
                ("closed", expect.len().to_string()),
                ("note", js("oracle agreed")),
            ],
        ));
    }
    assert!(lines.len() >= 256);
    assert!(duplicated > 50, "only {duplicated} duplicated-reason logs");
    write_log("cgr_08_property.jsonl", &lines);
}
