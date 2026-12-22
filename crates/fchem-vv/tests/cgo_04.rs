//! G-VV-CGO-04, oracle disagreement (BD-061.05; plan §48.11, §47.4, §48.10 CGR-05; PD-63).
//!
//! A disagreement opens a bead and turns the row `ungated`; it never raises a tolerance. Nothing here runs `br`:
//! [`open`] writes a bead request (`<CARGO_TARGET_TMPDIR>/cgo04-bead-requests/<hex>.json`) that a later step files,
//! and the record cites its digest. The row is red from the moment the disagreement is seen (fail-closed), judged by
//! the harness's own `judge`. A resolution is checked against the tolerance texts before and after it (committed
//! fixtures here; the runner reads them from the resolution's base and head): any entry change is refused (PD-63).
//!
//! What green does NOT prove: which side was wrong, or that the bead was filed and worked.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fchem_vv::gauntlet::oracle::disagreement::{
    BeadRequest, Observation, RecordCheck, Side, check_record, open, rule, tolerance_changes,
};
use fchem_vv::gauntlet::oracle::{b3, verdict};
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{AuditVerdict, GateId};
use fchem_vv::harness::log::{LogLine, json_str};
use fchem_vv::harness::{PairState, RedReason, RowState};
use support::Log;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cgo/cgo04")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(dir().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn rules(c: &RecordCheck) -> BTreeSet<&'static str> {
    c.findings.iter().map(|f| f.rule).collect()
}

fn observation() -> Observation {
    Observation {
        gate: GateId::G_VV_CG2_01,
        arm: "lj-energy-per-particle".into(),
        oracle_fixture: "lj-a".into(),
        oracle_value: -5.27,
        path_value: -5.273,
        row: "fixture-row/lj-energy".into(),
        against: Side::Path,
    }
}

fn line(log: &Log, c: &RecordCheck, expected: &str, tol: Option<(&str, &str)>) -> LogLine {
    let findings: Vec<String> = c
        .findings
        .iter()
        .map(|f| json_str(&f.to_string()))
        .collect();
    let mut l = LogLine::check("BD-061.05", format!("cgo-04/{}", c.subject), log.started)
        .outcome(if c.is_ok() { "PASS" } else { "FAIL" })
        .input("record", c.digest.clone())
        .extra("expected", json_str(expected))
        .extra("findings", format!("[{}]", findings.join(",")));
    if let Some((before, after)) = tol {
        l = l
            .input("tolerances_before", b3(before.as_bytes()))
            .input("tolerances_after", b3(after.as_bytes()));
    }
    l
}

/// A fail-closed case: name, record text, the tolerance texts supplied, the one rule expected.
type Case<'a> = (&'a str, String, Option<(&'a str, &'a str)>, &'static str);

fn tol() -> ToleranceFile {
    ToleranceFile::committed().expect("committed tolerances")
}

#[test]
fn cgo_04_disagreement_writes_a_bead_request_and_turns_the_row_ungated() {
    let mut log = Log::new("bd061_05_cgo04_open.jsonl");
    let committed =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fchem-gate-tolerances.toml"))
            .expect("the committed tolerance file");
    let opened = open(&observation());
    // The row is red on the disagreeing gate the moment it is seen, before anything is filed.
    assert_eq!(
        opened.row,
        RowState::Ungated(vec![(
            GateId::G_VV_CG2_01,
            PairState::Red(vec![RedReason::HonestFailed])
        )])
    );
    // The bead request is a record for a later step; it is content-addressed and the record cites its digest.
    let req: &BeadRequest = &opened.request;
    assert_eq!(req.against, "path");
    assert!(
        req.body.contains("Never resolve by raising a tolerance"),
        "{}",
        req.body
    );
    assert!(req.labels.contains(&"gate:cgo-04".to_owned()));
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cgo04-bead-requests");
    let path = req.write_to(&out).expect("write the bead request");
    let written = std::fs::read_to_string(&path).expect("read back");
    assert_eq!(written.trim_end(), req.to_json());
    assert_eq!(b3(req.to_json().as_bytes()), req.digest());
    assert!(
        opened
            .record
            .contains(&format!("bead_request = \"{}\"", req.digest()))
    );
    // The record it writes passes CGO-04 as an open disagreement.
    let c = check_record("opened", &opened.record, None);
    log.push(line(&log, &c, "PASS", None).input("bead_request", req.digest()));
    assert!(c.is_ok(), "{:?}\n{}", c.findings, opened.record);
    // Opening never touches the tolerance file.
    let after =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fchem-gate-tolerances.toml"))
            .expect("the committed tolerance file");
    assert_eq!(b3(&committed), b3(&after));
    log.finish();
}

#[test]
fn cgo_04_honest_resolution_that_moves_no_tolerance_passes() {
    let mut log = Log::new("bd061_05_cgo04_honest.jsonl");
    let (before, after) = (
        read("tolerances-before.toml"),
        read("tolerances-after-honest.toml"),
    );
    // The texts differ (a comment), the entries do not.
    assert_ne!(before, after);
    assert!(
        tolerance_changes(&before, &after)
            .expect("both parse")
            .is_empty()
    );
    let c = check_record(
        "resolved-honest",
        &read("resolved-honest.record.toml"),
        Some((&before, &after)),
    );
    log.push(line(&log, &c, "PASS", Some((&before, &after))));
    log.finish();
    assert!(c.is_ok(), "{:?}", c.findings);
    assert_eq!(
        verdict(GateId::G_VV_CGO_04, &c.findings, &tol()),
        AuditVerdict::Pass
    );
}

#[test]
fn cgo_04_planted_pd63_disagreement_closed_by_loosening_fails() {
    let mut log = Log::new("bd061_05_cgo04_planted.jsonl");
    let (before, after) = (
        read("tolerances-before.toml"),
        read("tolerances-after-pd63.toml"),
    );
    let c = check_record(
        "pd63",
        &read("pd63-closed-by-loosening.record.toml"),
        Some((&before, &after)),
    );
    log.push(line(&log, &c, "FAIL", Some((&before, &after))));
    log.finish();
    assert_eq!(
        rules(&c),
        BTreeSet::from([rule::TOLERANCE_MOVED]),
        "{:?}",
        c.findings
    );
    assert!(
        c.findings[0].detail.contains("G-VV-CG2-01"),
        "{}",
        c.findings[0].detail
    );
    assert!(matches!(
        verdict(GateId::G_VV_CGO_04, &c.findings, &tol()),
        AuditVerdict::Fail {
            gate: GateId::G_VV_CGO_04,
            ..
        }
    ));
}

#[test]
fn cgo_04_fail_closed_without_a_bead_an_ungated_row_or_verifiable_tolerances() {
    let mut log = Log::new("bd061_05_cgo04_refusals.jsonl");
    let honest = read("resolved-honest.record.toml");
    let (before, after) = (
        read("tolerances-before.toml"),
        read("tolerances-after-honest.toml"),
    );
    let tight = before.replace("bound            = 1e-6", "bound            = 1e-7");
    let cases: Vec<Case<'_>> = vec![
        (
            "no-bead",
            honest.replace("bead = \"fixture-bead-cgo04\"\n", ""),
            Some((&before, &after)),
            rule::NO_BEAD,
        ),
        (
            "bead-request-not-a-digest",
            honest.replace("bead = \"fixture-bead-cgo04\"", "bead_request = \"later\""),
            Some((&before, &after)),
            rule::NO_BEAD,
        ),
        (
            "row-left-gated",
            honest.replace("row_state = \"ungated\"", "row_state = \"gated\""),
            Some((&before, &after)),
            rule::ROW_NOT_UNGATED,
        ),
        (
            "texts-not-supplied",
            honest.clone(),
            None,
            rule::UNVERIFIABLE,
        ),
        (
            "texts-do-not-match",
            honest.clone(),
            Some((&after, &before)),
            rule::UNVERIFIABLE,
        ),
    ];
    for (name, text, tol_texts, expected) in &cases {
        let c = check_record(name, text, *tol_texts);
        log.push(line(&log, &c, "FAIL", *tol_texts));
        assert_eq!(
            rules(&c),
            BTreeSet::from([*expected]),
            "{name}: {:?}",
            c.findings
        );
    }
    // A tightening inside a resolution is refused too (fail-closed: CGR-05 owns tolerance changes).
    let rec = honest.replace(&b3(after.as_bytes()), &b3(tight.as_bytes()));
    let c = check_record("tightened", &rec, Some((&before, &tight)));
    assert_eq!(
        rules(&c),
        BTreeSet::from([rule::TOLERANCE_MOVED]),
        "{:?}",
        c.findings
    );
    // A malformed record (unknown gate, missing value) does not parse.
    for bad in [
        honest.replace("G-VV-CG2-01", "G-VV-CG2-99"),
        honest.replace("path_value = -5.273\n", ""),
        honest.replace("[resolution]", "[closure]"),
    ] {
        assert_eq!(
            rules(&check_record("bad", &bad, Some((&before, &after)))),
            BTreeSet::from([rule::MALFORMED])
        );
    }
    log.finish();
}

/// BD-061.06: the four oracle-policy gates are registered both ways (PD-60..PD-63 planted, an honest control each),
/// declare their kind, read an exact bound-0 entry, and name tests that exist in source. CGO-02..04 are run both ways
/// here through the harness's `ArmPair`; CGO-01's arms are xtask tests (`xtask/tests/cgo_01.rs`), PENDING here.
#[test]
fn cgo_01_to_04_pairs_are_registered_both_ways() {
    use fchem_vv::gauntlet::oracle::{fixture, transcription};
    use fchem_vv::gauntlet::tolerances::{Semantics, TolKey};
    use fchem_vv::gauntlet::{GateKind, PlantedDefectId as P};
    use fchem_vv::harness::source::SourceState;
    use fchem_vv::harness::{ArmEvidence, ArmPair, Observer};
    use fchem_vv::planted::{PlantedArm, Registry, entries};

    let tol = tol();
    let registry =
        Registry::new(entries::registered_pairs(), &tol).expect("the committed registry");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let observer = Observer {
        source_root: Some(root.clone()),
        ..Observer::default()
    };
    let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cgo");
    let rd =
        |rel: &str| std::fs::read_to_string(fx.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let deck = std::fs::read(fx.join("cgo02/honest/lj-fluid.deck")).expect("deck");
    let table = std::fs::read(fx.join("cgo03/si-defining-constants.tsv")).expect("table");
    let (before, after_h, after_p) = (
        rd("cgo04/tolerances-before.toml"),
        rd("cgo04/tolerances-after-honest.toml"),
        rd("cgo04/tolerances-after-pd63.toml"),
    );
    // (planted findings, honest findings) per gate, from the committed fixtures.
    let both = |gate: GateId| match gate {
        GateId::G_VV_CGO_02 => Some((
            fixture::check_header(
                "pd61",
                &rd("cgo02/planted/pd61-no-cutoff.toml"),
                Some(&deck),
            )
            .findings,
            fixture::check_header("lj-a", &rd("cgo02/honest/lj-a.toml"), Some(&deck)).findings,
        )),
        GateId::G_VV_CGO_03 => Some((
            transcription::check_record(
                "pd62",
                &rd("cgo03/pd62-self-signed.record.toml"),
                Some(&table),
            )
            .findings,
            transcription::check_record(
                "si",
                &rd("cgo03/si-defining-constants.record.toml"),
                Some(&table),
            )
            .findings,
        )),
        GateId::G_VV_CGO_04 => Some((
            check_record(
                "pd63",
                &rd("cgo04/pd63-closed-by-loosening.record.toml"),
                Some((&before, &after_p)),
            )
            .findings,
            check_record(
                "honest",
                &rd("cgo04/resolved-honest.record.toml"),
                Some((&before, &after_h)),
            )
            .findings,
        )),
        _ => None,
    };
    let mut log = Log::new("bd061_06_cgo_arms.jsonl");
    // Every registered arm, in the registry's order. `both` holds each gate's committed fixtures; cgo_03.rs runs the
    // CIAAW pack's arm.
    for (gate, pd, arms) in [
        (
            GateId::G_VV_CGO_01,
            P::PD_60,
            &["pd60-oracle-on-its-runtime-path"][..],
        ),
        (
            GateId::G_VV_CGO_02,
            P::PD_61,
            &["pd61-no-convention-vector"][..],
        ),
        (
            GateId::G_VV_CGO_03,
            P::PD_62,
            &["ciaaw-pack", "pd62-self-signed"][..],
        ),
        (
            GateId::G_VV_CGO_04,
            P::PD_63,
            &["pd63-closed-by-loosening"][..],
        ),
    ] {
        assert_eq!(
            gate.declared_kind(),
            Some(GateKind::DeterministicInvariant),
            "{gate}"
        );
        let entry = tol
            .get(&TolKey::gate(gate))
            .unwrap_or_else(|| panic!("{gate}: no tolerance entry"));
        assert!(
            matches!(entry.semantics, Semantics::Exact { .. }) && entry.bound() == 0.0,
            "{gate}"
        );
        let pairs: Vec<_> = registry.pairs().iter().filter(|p| p.gate == gate).collect();
        let names: Vec<_> = pairs.iter().map(|p| p.arm).collect();
        assert_eq!(names, arms, "{gate}");
        for p in pairs {
            let PlantedArm::Defect { id, test: planted } = p.planted else {
                panic!("{gate}: not a planted defect arm")
            };
            assert_eq!(id, pd, "{gate}");
            for t in [planted, p.honest] {
                assert_eq!(
                    observer.source_state(&t),
                    Some(SourceState::Present),
                    "{gate}: {t}"
                );
            }
            let line = LogLine::check(
                "BD-061.06",
                format!("cgo-arms/{gate}/{}", p.arm),
                log.started,
            )
            .input("tolerances", b3(tol.render().as_bytes()))
            .extra("planted_defect", json_str(pd.as_str()))
            .extra("planted_test", json_str(&planted.to_string()))
            .extra("honest_test", json_str(&p.honest.to_string()));
            match both(gate).filter(|_| p.arm != "ciaaw-pack") {
                Some((planted_f, honest_f)) => {
                    let pv = verdict(gate, &planted_f, &tol);
                    let hv = verdict(gate, &honest_f, &tol);
                    let state = ArmPair {
                        planted: ArmEvidence::Verdict(pv),
                        honest: ArmEvidence::Verdict(hv),
                    }
                    .state();
                    assert_eq!(
                        state,
                        PairState::Live,
                        "{gate}: planted {pv:?}, honest {hv:?}"
                    );
                    log.push(line.extra("arm_state", json_str("live")));
                }
                None => log.push(
                    line.outcome("PENDING")
                        .extra("arm_state", json_str(&format!("run by {planted}"))),
                ),
            }
        }
    }
    log.finish();
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CGO-04's null run over 1,024 seeded cases. Each case respells the honest arm's three TOML texts,
/// the resolved record and the tolerance texts before and after its resolution, and the record `open` writes.
/// - Every text: root and table keys in another order (`history` rows keep their order; their inline keys move), bare
///   or quoted keys, padding, indentation, blank and comment lines, trailing comments, `\uXXXX` escapes, arrays split
///   over lines with or without a trailing comma, and CRLF line ends.
/// - Every float keeps its decimal value under a new spelling (`-5.27` as `-527e-2`, `1e-6` as `0.000_001`, `1E-6`,
///   `+10e-7` ...): the parser reads each as the same double, and both readers read numbers as `f64`.
/// - The resolved record cites the respelled tolerance texts' digests, as the runner's does when it reads them from
///   the resolution's base and head.
///
/// A false alarm is a check that differs from the committed inputs' (pass, subject, record apart from the cited
/// digests, findings), a resolution that does not cite the texts it is given, a tolerance change found between the
/// respelled texts, or a gate verdict other than Pass. The planted checks depend on format: one compares the before and
/// after texts' entry lines as text, and one compares their entries by position. Neither alarms on the committed pair
/// (which differ only in a comment); both must alarm on the same variants.
#[test]
fn fw60_02b_cgo_04_null_variants_over_respelled_records_and_tolerance_texts() {
    use std::collections::BTreeSet;

    use fchem_vv::gauntlet::oracle::disagreement::DisagreementRecord;
    use fchem_vv::gauntlet::toml::{self, Document, Value};
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_244);
    let tol = tol();
    let (before, after, record) = (
        read("tolerances-before.toml"),
        read("tolerances-after-honest.toml"),
        read("resolved-honest.record.toml"),
    );
    let opened = open(&observation()).record;
    let parse = |t: &str| toml::parse(t).expect("a committed text parses");
    let (before_doc, after_doc, record_doc, opened_doc) = (
        parse(&before),
        parse(&after),
        parse(&record),
        parse(&opened),
    );
    let tol_opts = nulls::TomlOpts {
        tables: nulls::Tables::Fixed,
        int_as_float: &[
            "bound",
            "error_enclosure",
            "honest_residual",
            "planted_residual",
            "detection_floor",
        ],
    };
    let rec_opts = nulls::TomlOpts {
        tables: nulls::Tables::Fixed,
        int_as_float: &["oracle_value", "path_value"],
    };
    let unresolved = |r: &Option<DisagreementRecord>| {
        r.clone().map(|r| DisagreementRecord {
            resolution: None,
            ..r
        })
    };
    let view = |c: &RecordCheck| {
        (
            c.is_ok(),
            c.subject.clone(),
            unresolved(&c.record),
            c.findings.clone(),
        )
    };
    let want_resolved = check_record("resolved-honest", &record, Some((&before, &after)));
    let want_opened = check_record("opened", &opened, None);
    assert!(want_resolved.is_ok() && want_opened.is_ok());
    // The planted checks: entry lines compared as text (comments and blank lines dropped), and entries by position.
    let lines = |t: &str| -> BTreeSet<String> {
        t.lines()
            .map(|l| l.split('#').next().unwrap_or("").trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    };
    let by_position = |b: &str, a: &str| -> bool {
        let entries = |t: &str| -> Vec<Vec<(String, Value)>> {
            toml::parse(t)
                .map(|d| d.tables.into_iter().map(|t| t.entries).collect())
                .unwrap_or_default()
        };
        entries(b) != entries(a)
    };
    assert!(
        lines(&before) == lines(&after) && !by_position(&before, &after),
        "a planted check alarms on the committed pair"
    );
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let b = nulls::toml_variant(&before_doc, &mut rng, &tol_opts);
        let a = nulls::toml_variant(&after_doc, &mut rng, &tol_opts);
        let mut cited: Document = record_doc.clone();
        for t in cited.tables.iter_mut().filter(|t| t.path == ["resolution"]) {
            for (k, v) in &mut t.entries {
                match k.as_str() {
                    "tolerances_before" => *v = Value::Str(b3(b.as_bytes())),
                    "tolerances_after" => *v = Value::Str(b3(a.as_bytes())),
                    _ => {}
                }
            }
        }
        let r = nulls::toml_variant(&cited, &mut rng, &rec_opts);
        let o = nulls::toml_variant(&opened_doc, &mut rng, &rec_opts);
        let resolved = check_record("resolved-honest", &r, Some((&b, &a)));
        let reopened = check_record("opened", &o, None);
        let cites = resolved.record.as_ref().and_then(|r| r.resolution.clone())
            == Some((b3(b.as_bytes()), b3(a.as_bytes())));
        let unchanged = tolerance_changes(&b, &a).is_ok_and(|c| c.is_empty());
        for (c, want, text, extra_ok) in [
            (&resolved, &want_resolved, &r, cites && unchanged),
            (&reopened, &want_opened, &o, true),
        ] {
            variants += 1;
            if view(c) != view(want)
                || !extra_ok
                || verdict(GateId::G_VV_CGO_04, &c.findings, &tol) != AuditVerdict::Pass
            {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("case {i}: {:?} cites {cites} unchanged {unchanged}\n{text}\n--- before\n{b}\n--- after\n{a}", c.findings));
                }
            }
        }
        planted_text += usize::from(lines(&b) != lines(&a));
        planted_order += usize::from(by_position(&b, &a));
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CGO-04\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order},\"tolerance_pairs\":{VARIANTS}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
