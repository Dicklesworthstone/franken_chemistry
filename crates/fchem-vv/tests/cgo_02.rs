//! G-VV-CGO-02, offline external fixtures (BD-061.03; plan §48.11, §33.4, §47.4, §47.6 rule 1; RISK-20; PD-61).
//!
//! §47.4 (cited): external chemistry codes (MD engines, Cantera, RDKit/InChI and similar) are oracles only: run
//! offline, never linked, never called through FFI, never translated; no copyleft or unlicensed source is read in
//! order to port it; parameter sets with unresolved rights (TraPPE, D-012) stay dev-only fixtures; and a disagreement
//! opens a bead without moving a tolerance (CGO-04). Their outputs enter only as committed fixtures whose header
//! records tool, version, input-deck hash, licence class and the full convention vector.
//!
//! Committed fixtures only: every header here is a file under `tests/fixtures/cgo/cgo02/` (SYNTHETIC headers: no
//! external tool is run, at test time or ever, for these tests). The real tree's oracle fixtures (`tests/oracles/`,
//! BD-026) and CI command (`docs/delivery/CI.md`, BD-003.02) are scanned and reported; while either is absent the
//! line says so and nothing passes on it.
//!
//! What green does NOT prove: that a fixture's numbers are right, that the tool was run with that deck, or the
//! clean-room lint (BD-026).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fchem_vv::gauntlet::oracle::fixture::{
    CONVENTION_FIELDS, CiScan, CiTree, HeaderCheck, IDENTITY_FIELDS, LicenceClass, admit_agreement,
    agreement_evidence, check_header, rule, scan_ci, scan_fixture_dir, scan_repo_ci,
};
use fchem_vv::gauntlet::oracle::{Finding, verdict};
use fchem_vv::gauntlet::tolerances::{TolKey, ToleranceFile};
use fchem_vv::gauntlet::{AuditVerdict, FixtureRef, GateId, PlantedDefectId};
use fchem_vv::harness::log::{LogLine, json_str};
use fchem_vv::harness::{
    ArmEvidence, ArmPair, Evaluation, PairReport, PairState, RedReason, Row, RowState,
};
use fchem_vv::planted::{LivenessPair, PlantedArm};
use support::Log;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cgo/cgo02")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(dir().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn deck() -> Vec<u8> {
    std::fs::read(dir().join("honest/lj-fluid.deck")).expect("the committed deck")
}

fn header(rel: &str) -> HeaderCheck {
    check_header(rel, &read(rel), Some(&deck()))
}

fn rules(findings: &[Finding]) -> BTreeSet<&'static str> {
    findings.iter().map(|f| f.rule).collect()
}

/// `text` with the line assigning `key` removed (the first one, at the root or in `[convention]`).
fn without(text: &str, key: &str) -> String {
    let prefix = format!("{key} =");
    let mut done = false;
    text.lines()
        .filter(|l| {
            let hit = !done && l.starts_with(&prefix);
            done |= hit;
            !hit
        })
        .map(|l| format!("{l}\n"))
        .collect()
}

/// `text` with `key`'s value replaced by the TOML literal `value`.
fn with_value(text: &str, key: &str, value: &str) -> String {
    let prefix = format!("{key} =");
    text.lines()
        .map(|l| {
            if l.starts_with(&prefix) {
                format!("{key} = {value}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

fn tol() -> ToleranceFile {
    ToleranceFile::committed().expect("committed tolerances")
}

/// One §56.0 line per fixture: stage `cgo-02/<fixture>`, the header digest, `refusal` null (§29.6 has no code for
/// this check), the missing field names in the diagnostics.
fn fixture_line(log: &Log, c: &HeaderCheck, expect_pass: bool) -> LogLine {
    let missing: Vec<String> = c.missing.iter().map(|m| json_str(m)).collect();
    let findings: Vec<String> = c
        .findings
        .iter()
        .map(|f| json_str(&f.to_string()))
        .collect();
    LogLine::check("BD-061.03", format!("cgo-02/{}", c.subject), log.started)
        .outcome(if c.is_ok() { "PASS" } else { "FAIL" })
        .refusal(None)
        .input("header", c.digest.clone())
        .extra(
            "expected",
            json_str(if expect_pass { "PASS" } else { "FAIL" }),
        )
        .extra("missing_fields", format!("[{}]", missing.join(",")))
        .extra("findings", format!("[{}]", findings.join(",")))
}

#[test]
fn cgo_02_honest_complete_committed_fixtures_pass() {
    let mut log = Log::new("bd061_03_cgo02_honest.jsonl");
    let checks = [header("honest/lj-a.toml"), header("honest/lj-b.toml")];
    for c in &checks {
        log.push(fixture_line(&log, c, true));
        assert!(c.is_ok(), "{}: {:?}", c.subject, c.findings);
        let h = c.header.as_ref().expect("a passing header");
        assert_eq!(h.convention.len(), CONVENTION_FIELDS.len());
        assert_eq!(h.input_hash, fchem_vv::gauntlet::oracle::b3(&deck()));
    }
    assert_eq!(
        checks[0].header.as_ref().map(|h| h.licence_class),
        Some(LicenceClass::Gpl)
    );
    // The same committed scan the real tree gets: every header of the honest directory passes.
    let scanned = scan_fixture_dir(&dir().join("honest"));
    assert_eq!(scanned.len(), 2);
    assert!(scanned.iter().all(|(_, c)| c.is_ok()));
    let all: Vec<Finding> = checks.iter().flat_map(|c| c.findings.clone()).collect();
    assert_eq!(
        verdict(GateId::G_VV_CGO_02, &all, &tol()),
        AuditVerdict::Pass
    );
    log.finish();
}

#[test]
fn cgo_02_planted_pd61_fixture_without_a_cutoff_fails() {
    let mut log = Log::new("bd061_03_cgo02_planted.jsonl");
    let c = header("planted/pd61-no-cutoff.toml");
    log.push(fixture_line(&log, &c, false));
    log.finish();
    assert_eq!(c.missing, vec!["convention.cutoff".to_owned()]);
    assert_eq!(
        rules(&c.findings),
        BTreeSet::from([rule::MISSING_CONVENTION])
    );
    assert!(c.header.is_none());
    assert!(matches!(
        verdict(GateId::G_VV_CGO_02, &c.findings, &tol()),
        AuditVerdict::Fail {
            gate: GateId::G_VV_CGO_02,
            ..
        }
    ));
}

#[test]
fn cgo_02_a_fixture_missing_any_field_fails() {
    let honest = read("honest/lj-a.toml");
    let mut log = Log::new("bd061_03_cgo02_fields.jsonl");
    let fields: Vec<(&str, String)> = IDENTITY_FIELDS
        .iter()
        .map(|f| (*f, (*f).to_owned()))
        .chain(
            CONVENTION_FIELDS
                .iter()
                .map(|f| (*f, format!("convention.{f}"))),
        )
        .collect();
    for (key, name) in &fields {
        for (how, text) in [
            ("absent", without(&honest, key)),
            ("blank", with_value(&honest, key, "\"  \"")),
        ] {
            let subject = format!("lj-a-{how}-{}", name.replace('.', "-"));
            let c = check_header(&subject, &text, Some(&deck()));
            log.push(fixture_line(&log, &c, false));
            assert!(!c.is_ok(), "{name} {how}: accepted");
            assert_eq!(c.missing, vec![name.clone()], "{name} {how}");
            let expected = if name.starts_with("convention.") {
                rule::MISSING_CONVENTION
            } else {
                rule::MISSING_FIELD
            };
            assert!(
                rules(&c.findings).contains(expected),
                "{name} {how}: {:?}",
                c.findings
            );
        }
    }
    // A whole convention table missing names all eight fields.
    let cut = honest
        .split("[convention]")
        .next()
        .expect("text")
        .to_owned();
    let c = check_header("no-convention", &cut, Some(&deck()));
    assert_eq!(c.missing.len(), CONVENTION_FIELDS.len());
    // The input deck must hash to input_hash, and must be committed when named.
    let c = check_header("lj-a", &honest, Some(b"a different deck\n"));
    assert_eq!(rules(&c.findings), BTreeSet::from([rule::DECK_MISMATCH]));
    let c = check_header("lj-a", &honest, None);
    assert_eq!(rules(&c.findings), BTreeSet::from([rule::DECK_MISMATCH]));
    // input_hash shape; §33.4 classes (proprietary, academic and NC are a hard reject).
    let c = check_header(
        "lj-a",
        &with_value(&honest, "input_hash", "\"sha256:00\""),
        Some(&deck()),
    );
    assert!(rules(&c.findings).contains(rule::INPUT_HASH));
    for class in ["proprietary", "nc", "academic"] {
        let c = check_header(
            "lj-a",
            &with_value(&honest, "licence_class", &format!("\"{class}\"")),
            Some(&deck()),
        );
        assert_eq!(
            rules(&c.findings),
            BTreeSet::from([rule::LICENCE_CLASS]),
            "{class}"
        );
    }
    // Wrong schema, unknown key, unknown convention field.
    for text in [
        honest.replace("oracle-fixture-v1", "oracle-fixture-v0"),
        honest.replace("version =", "extra = \"x\"\nversion ="),
        honest.replace("units =", "colour = \"Verified\"\nunits ="),
    ] {
        assert!(rules(&check_header("x", &text, Some(&deck())).findings).contains(rule::MALFORMED));
    }
    log.finish();
}

/// The Lennard-Jones tail energy per particle beyond `rc` (reduced units, ε = σ = 1) at reduced density `rho`:
/// u_tail = (8/3) π ρ [ (1/3) rc⁻⁹ − rc⁻³ ].
fn lj_tail(rho: f64, rc: f64) -> f64 {
    8.0 / 3.0 * std::f64::consts::PI * rho * (rc.powi(-9) / 3.0 - rc.powi(-3))
}

fn risk20_arm(gate: GateId, honest: AuditVerdict) -> (PairState, RowState) {
    let pair = LivenessPair {
        gate,
        arm: "lj-energy-per-particle",
        planted: PlantedArm::Defect {
            id: PlantedDefectId::PD_61,
            test: FixtureRef::new("fchem-vv", "tests/cgo_02.rs", "planted"),
        },
        honest: FixtureRef::new("fchem-vv", "tests/cgo_02.rs", "honest"),
        tol: TolKey::gate(gate),
    };
    let planted = ArmEvidence::Verdict(AuditVerdict::Fail {
        gate,
        residual: 1.0,
        bound: 0.0,
    });
    let honest = ArmEvidence::Verdict(honest);
    let state = ArmPair { planted, honest }.state();
    let eval = Evaluation {
        arms: vec![PairReport {
            pair,
            planted,
            honest,
            state: state.clone(),
        }],
    };
    let row = Row {
        id: "fixture-row/lj-energy".into(),
        battery: BTreeSet::from([gate]),
    };
    (state, eval.row_state(&row))
}

/// RISK-20 (PD-05, PD-61): two oracles agreeing under one undeclared cutoff convention give no passing gate arm, so
/// no row can turn green; agreement certifies conventions, not physics.
#[test]
fn cgo_02_risk20_agreement_without_a_convention_vector_turns_no_row_green() {
    let mut log = Log::new("bd061_03_cgo02_risk20.jsonl");
    // PD-05's size: the 2.5σ–4σ shell carries 0.32 ε per particle at ρ* = 0.8.
    let shell = lj_tail(0.8, 2.5) - lj_tail(0.8, 4.0);
    assert_eq!((shell * 100.0).round(), -32.0, "shell {shell}");
    // Both oracles truncate at 2.5σ without saying so: they agree with each other exactly and differ from a 4σ path by
    // the shell. Their agreement says nothing about which convention is right.
    let undeclared: Vec<HeaderCheck> = ["honest/lj-a.toml", "honest/lj-b.toml"]
        .iter()
        .map(|rel| check_header(rel, &without(&read(rel), "cutoff"), Some(&deck())))
        .collect();
    let findings = admit_agreement(&undeclared);
    assert!(
        rules(&findings).contains(rule::AGREEMENT_UNDECLARED),
        "{findings:?}"
    );
    let evidence = agreement_evidence(&undeclared);
    assert!(matches!(evidence, AuditVerdict::NotApplicable { .. }));
    for gate in [GateId::G_VV_CG2_01, GateId::G_VV_CGO_02] {
        let (state, row) = risk20_arm(gate, evidence);
        assert_eq!(
            state,
            PairState::Red(vec![RedReason::HonestNotApplicable]),
            "{gate}"
        );
        assert!(matches!(row, RowState::Ungated(_)), "{gate}: {row:?}");
    }
    log.push(
        LogLine::check(
            "BD-061.03",
            "cgo-02/risk20-undeclared-agreement",
            log.started,
        )
        .outcome("PASS")
        .input("lj-a", undeclared[0].digest.clone())
        .input("lj-b", undeclared[1].digest.clone())
        .extra("shell_energy_per_particle", format!("{shell:.6}"))
        .extra("arm_state", json_str("red: honest-not-applicable"))
        .extra("row_state", json_str("ungated")),
    );

    // Declared but different cutoffs: refused, naming the field that differs.
    let b4 = with_value(&read("honest/lj-b.toml"), "cutoff", "\"4.0 sigma\"");
    let mismatched = [
        header("honest/lj-a.toml"),
        check_header("lj-b-4sigma", &b4, Some(&deck())),
    ];
    let findings = admit_agreement(&mismatched);
    assert_eq!(rules(&findings), BTreeSet::from([rule::AGREEMENT_MISMATCH]));
    assert!(
        findings[0].detail.contains("\"cutoff\""),
        "{}",
        findings[0].detail
    );
    // One fixture is not an agreement.
    assert_eq!(
        rules(&admit_agreement(&mismatched[..1])),
        BTreeSet::from([rule::AGREEMENT_SIZE])
    );

    // The honest control: both declare the same full vector, and only then is the agreement evidence.
    let matched = [header("honest/lj-a.toml"), header("honest/lj-b.toml")];
    assert!(admit_agreement(&matched).is_empty());
    let (state, row) = risk20_arm(GateId::G_VV_CG2_01, agreement_evidence(&matched));
    assert_eq!(state, PairState::Live);
    assert_eq!(row, RowState::Gated);
    log.push(
        LogLine::check("BD-061.03", "cgo-02/risk20-matched-agreement", log.started)
            .input("lj-a", matched[0].digest.clone())
            .input("lj-b", matched[1].digest.clone())
            .extra("arm_state", json_str("live")),
    );
    log.finish();
}

fn tree<'a>(
    ci_md: Option<&'a str>,
    workflows: &[&str],
    read: &'a dyn Fn(&str) -> Option<String>,
) -> CiTree<'a> {
    CiTree {
        ci_md,
        workflows: workflows.iter().map(|w| (*w).to_owned()).collect(),
        read,
    }
}

const CI_MD: &str = "# CI\n\nThe one CI command, run through DSR on an rch worker:\n\n```sh\n./scripts/ci.sh\n```\n";

const CI_SH: &str = "#!/bin/sh\nset -eu\ncargo fmt --all --check\nsh scripts/test.sh\n";

const TEST_SH: &str = "#!/bin/sh\n# runs the workspace tests\ncargo test --workspace --locked\n";

/// A CI step that generates a fixture fails: a planted external-tool invocation in a script the CI command runs is
/// found, and the same script without it passes. A workflow file is itself a defect.
#[test]
fn cgo_02_a_ci_step_that_generates_a_fixture_fails() {
    let mut log = Log::new("bd061_03_cgo02_ci.jsonl");
    let scan = |test_sh: &str, workflows: &[&str]| {
        let files: BTreeMap<&'static str, String> = BTreeMap::from([
            ("scripts/ci.sh", CI_SH.to_owned()),
            ("scripts/test.sh", test_sh.to_owned()),
        ]);
        let read = |p: &str| files.get(p).cloned();
        scan_ci(&tree(Some(CI_MD), workflows, &read))
    };
    let honest = scan(TEST_SH, &[]);
    let CiScan::Scanned { files, findings } = &honest else {
        panic!("{honest:?}")
    };
    assert_eq!(
        files,
        &["docs/delivery/CI.md", "scripts/ci.sh", "scripts/test.sh"]
    );
    assert!(findings.is_empty(), "{findings:?}");

    for (tool_line, tool) in [
        ("lmp -in tests/oracles/lj.in > tests/oracles/lj.out", "lmp"),
        ("/usr/local/bin/gmx mdrun -deffnm lj", "gmx"),
        (
            "python3 -c 'import cantera' && ck2yaml --input=mech.inp",
            "ck2yaml",
        ),
        ("obabel in.sdf -O out.smi", "obabel"),
    ] {
        let planted = scan(&format!("{TEST_SH}{tool_line}\n"), &[]);
        let CiScan::Scanned { findings, .. } = &planted else {
            panic!("{planted:?}")
        };
        assert_eq!(
            rules(findings),
            BTreeSet::from([rule::TOOL_IN_CI]),
            "{tool_line}"
        );
        assert!(
            findings
                .iter()
                .all(|f| f.subject.starts_with("scripts/test.sh:")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.detail.contains(&format!("`{tool}`"))),
            "{findings:?}"
        );
        log.push(
            LogLine::check(
                "BD-061.03",
                format!("cgo-02/ci-planted-{tool}"),
                log.started,
            )
            .outcome("FAIL")
            .input("script", fchem_vv::harness::log::b3(tool_line.as_bytes()))
            .extra("expected", json_str("FAIL")),
        );
    }
    // The tool name inside an ordinary word, a comment or a path segment is not an invocation.
    let quiet = scan(
        &format!("{TEST_SH}# lmp is never run here\ncargo test -p fchem-rung-md-lmp-free\n"),
        &[],
    );
    assert!(
        matches!(&quiet, CiScan::Scanned { findings, .. } if findings.is_empty()),
        "{quiet:?}"
    );
    // A workflow file is a defect, with or without a CI document.
    let wf = scan(TEST_SH, &[".github/workflows/ci.yml"]);
    assert!(
        matches!(&wf, CiScan::Scanned { findings, .. } if rules(findings) == BTreeSet::from([rule::WORKFLOW]))
    );
    let none = |_: &str| None;
    let absent = scan_ci(&tree(None, &[".github/workflows/x.yml"], &none));
    assert!(
        matches!(&absent, CiScan::Unavailable { findings } if findings.len() == 1),
        "{absent:?}"
    );
    log.push(
        LogLine::check("BD-061.03", "cgo-02/ci-honest", log.started)
            .input("ci_md", fchem_vv::harness::log::b3(CI_MD.as_bytes()))
            .input("ci_sh", fchem_vv::harness::log::b3(CI_SH.as_bytes()))
            .input("test_sh", fchem_vv::harness::log::b3(TEST_SH.as_bytes()))
            .extra("files", "3".into()),
    );
    log.finish();
}

/// The real tree: oracle fixtures under `tests/oracles/` (none exist yet: PENDING, never PASS) and the CI command of
/// `docs/delivery/CI.md` (BD-003.02; `Unavailable` while it does not exist). No workflow file exists either way.
#[test]
fn cgo_02_real_tree_fixtures_and_ci_command_are_scanned() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut log = Log::new("bd061_03_cgo02_real_tree.jsonl");
    let fixtures = scan_fixture_dir(&root.join("tests/oracles"));
    for (_, c) in &fixtures {
        log.push(fixture_line(&log, c, true));
        assert!(c.is_ok(), "{}: {:?}", c.subject, c.findings);
    }
    if fixtures.is_empty() {
        log.push(
            LogLine::check("BD-061.03", "cgo-02/tests-oracles", log.started)
                .outcome("PENDING")
                .input("listing", fchem_vv::harness::log::b3(b""))
                .extra("fixtures", "0".into())
                .extra(
                    "reason",
                    json_str("no committed oracle fixture under tests/oracles/ yet (BD-026)"),
                ),
        );
    }
    let ci = scan_repo_ci(&root);
    let ci_md = std::fs::read(root.join("docs/delivery/CI.md")).unwrap_or_default();
    let (outcome, findings) = match &ci {
        CiScan::Unavailable { findings } => ("Unavailable", findings),
        CiScan::Scanned { findings, .. } => {
            (if findings.is_empty() { "PASS" } else { "FAIL" }, findings)
        }
    };
    log.push(
        LogLine::check("BD-061.03", "cgo-02/ci-command", log.started)
            .outcome(outcome)
            .input("ci_md", fchem_vv::harness::log::b3(&ci_md))
            .extra("findings", findings.len().to_string())
            .extra(
                "reason",
                json_str(match ci {
                    CiScan::Unavailable { .. } => {
                        "docs/delivery/CI.md does not exist yet (BD-003.02)"
                    }
                    CiScan::Scanned { .. } => "scanned the CI command and every script it runs",
                }),
            ),
    );
    log.finish();
    assert!(findings.is_empty(), "{findings:?}");
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CGO-02's null run over 1,024 seeded cases, each respelling both honest headers (`lj-a`, `lj-b`):
/// root keys and `[convention]` keys in another order, bare or quoted keys, padding, indentation, blank and comment
/// lines, trailing comments, `\uXXXX` escapes and CRLF line ends. `check_header` looks every field up by name and
/// reads strings decoded, so none of these is meaning. The headers hold no number to respell.
///
/// A false alarm is a respelled header whose check differs from the committed one's (pass, subject, parsed header,
/// findings, missing fields), or a respelled pair whose agreement is not admitted or whose gate verdict is not Pass.
/// The planted checks depend on format: one keyed on the header's byte digest (its §56.0 input), and a positional one
/// that reads each field at its committed position. Both must alarm on the same variants.
#[test]
fn fw60_02b_cgo_02_null_variants_over_respelled_headers() {
    use fchem_vv::gauntlet::toml::{self, Document, Value};
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_242);
    let deck = deck();
    let tol = tol();
    let honest: Vec<(&str, String)> = ["honest/lj-a.toml", "honest/lj-b.toml"]
        .into_iter()
        .map(|rel| (rel, read(rel)))
        .collect();
    let docs: Vec<Document> = honest
        .iter()
        .map(|(_, t)| toml::parse(t).expect("the committed header parses"))
        .collect();
    let view = |c: &HeaderCheck| {
        (
            c.is_ok(),
            c.subject.clone(),
            c.header.clone(),
            c.findings.clone(),
            c.missing.clone(),
        )
    };
    let want: Vec<HeaderCheck> = honest
        .iter()
        .map(|(rel, t)| check_header(rel, t, Some(&deck)))
        .collect();
    assert!(want.iter().all(HeaderCheck::is_ok));
    // The positional reading: every root and table value in the order the text writes it.
    let positional = |d: &Document| -> Vec<Value> {
        d.root
            .iter()
            .chain(d.tables.iter().flat_map(|t| t.entries.iter()))
            .map(|(_, v)| v.clone())
            .collect()
    };
    let opts = nulls::TomlOpts {
        tables: nulls::Tables::Fixed,
        int_as_float: &[],
    };
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_digest, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let mut checks = Vec::new();
        for (k, (rel, _)) in honest.iter().enumerate() {
            let text = nulls::toml_variant(&docs[k], &mut rng, &opts);
            variants += 1;
            let c = check_header(rel, &text, Some(&deck));
            if view(&c) != view(&want[k]) {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("case {i} {rel}: {:?}\n{text}", c.findings));
                }
            }
            planted_digest += usize::from(c.digest != want[k].digest);
            planted_order +=
                usize::from(toml::parse(&text).map(|d| positional(&d)) != Ok(positional(&docs[k])));
            checks.push(c);
        }
        let all: Vec<Finding> = checks.iter().flat_map(|c| c.findings.clone()).collect();
        if !admit_agreement(&checks).is_empty()
            || verdict(GateId::G_VV_CGO_02, &all, &tol) != AuditVerdict::Pass
        {
            false_alarms += 1;
            if first.len() < 5 {
                first.push(format!(
                    "case {i}: agreement {:?}",
                    admit_agreement(&checks)
                ));
            }
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CGO-02\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_digest_alarms\":{planted_digest},\
         \"planted_order_alarms\":{planted_order},\"agreements\":{VARIANTS}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_digest > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
