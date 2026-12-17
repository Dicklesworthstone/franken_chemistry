//! BD-058.03: `fchem-gate-tolerances.toml` and the literal-bound lint (INV-VV-02).
//!
//! Green proves: the committed file parses, its CG1-02 entry carries every §48.13 `numerical` field and the fs-mms
//! bound; per-arm keys load; each missing or contradictory field is refused; a rendered file reads back equal; a test
//! comparing against a literal bound is flagged and fchem-vv's own gate tests are clean. It does NOT prove a bound is
//! well calibrated beyond the recorded honest and planted residuals (OPEN-VV-08), nor police later changes (CGR-05 is
//! BD-060's), nor catch a bound hidden behind a `const` (see `gauntlet::lint`).

mod support;

use fchem_vv::gauntlet::lint::{LintRule, literal_bounds};
use fchem_vv::gauntlet::tolerances::{
    DetectionFloor, HistoryRow, MarginClass, SCHEMA, Semantics, TolEntry, TolKey, ToleranceFile,
};
use fchem_vv::gauntlet::{GateId, exceeds};
use fchem_vv::harness::log::{LogLine, b3, json_f64, json_str};
use support::{CASES, Log, Rng, base_seed, case_seed, seed_input};

const COMMITTED: &str = include_str!("../fchem-gate-tolerances.toml");

const HISTORY: &str = "history = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-058.03\", evidence = \"e\" },\n]\n";

fn numerical_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("semantics", "\"numerical\""),
        ("quantity", "\"q\""),
        ("bound", "0.2"),
        ("error_enclosure", "1e-12"),
        ("honest_residual", "0.0"),
        ("planted_residual", "1.34"),
        ("margin_class", "\"thin-margin\""),
    ]
}

fn file_with(fields: &[(&str, &str)], history: bool) -> String {
    let mut s = format!("schema = \"{SCHEMA}\"\n[gate.\"G-VV-CG1-02\"]\n");
    for (k, v) in fields {
        s.push_str(&format!("{k} = {v}\n"));
    }
    if history {
        s.push_str(HISTORY);
    }
    s
}

#[test]
fn cg1_02_entry_loads_with_every_numerical_field() {
    let tol = ToleranceFile::committed().expect("the committed file parses");
    let entry = tol
        .get(&TolKey::gate(GateId::G_VV_CG1_02))
        .expect("the CG1-02 entry");
    let Semantics::Numerical {
        quantity,
        bound,
        error_enclosure,
        honest_residual,
        planted_residual,
        margin_class,
        ..
    } = &entry.semantics
    else {
        panic!("CG1-02 is numerical, got {}", entry.semantics.name());
    };
    assert!(!quantity.is_empty());
    assert_eq!(
        bound.to_bits(),
        fs_mms::ORDER_GATE_TOLERANCE.to_bits(),
        "the bound is fs-mms's"
    );
    assert_eq!(
        *margin_class,
        MarginClass::classify(
            *bound,
            *error_enclosure,
            *honest_residual,
            *planted_residual
        )
    );
    assert_eq!(*margin_class, MarginClass::ThinMargin);
    assert!(!entry.history.is_empty());
    let mut log = Log::new("bd058_03_entries.jsonl");
    for (gate, arm, e) in tol.entries() {
        log.push(
            LogLine::check("BD-058.03", format!("tolerances/load/{gate}"), log.started)
                .input("tolerances", b3(COMMITTED.as_bytes()))
                .extra("arm", arm.map_or("null".into(), json_str))
                .extra("semantics", json_str(e.semantics.name()))
                .extra("bound", json_f64(e.bound()))
                .extra("history_rows", e.history.len().to_string()),
        );
    }
    log.finish();
}

/// FW-60.01: every numerical entry of the committed file records a measured detection floor, which the reader has
/// checked against its bound. The floor's own test reproduces the number (for CG1-02, `tests/cg1_02.rs`).
#[test]
fn every_committed_numerical_entry_has_a_detection_floor() {
    let tol = ToleranceFile::committed().expect("the committed file parses");
    let mut numerical = 0;
    for (gate, arm, e) in tol.entries() {
        if let Semantics::Numerical {
            detection_floor, ..
        } = &e.semantics
        {
            numerical += 1;
            let floor = detection_floor
                .as_ref()
                .unwrap_or_else(|| panic!("{gate} {arm:?} has no detection floor"));
            assert!(
                COMMITTED.contains(&format!("\"{}\"", floor.evidence)),
                "{gate}: floor evidence {}",
                floor.evidence
            );
        }
    }
    assert!(numerical > 0, "the committed file has no numerical entry");
}

#[test]
fn per_arm_entries_load() {
    let text = format!(
        "schema = \"{SCHEMA}\"\n[gate.\"G-VV-CGR-06\".arm.\"ignored-planted\"]\nsemantics = \"exact\"\nquantity = \"q\"\n\
         bound = 0\n{HISTORY}"
    );
    let tol = ToleranceFile::parse(&text).expect("a per-arm entry");
    assert!(
        tol.get(&TolKey::arm(GateId::G_VV_CGR_06, "ignored-planted"))
            .is_some()
    );
    assert!(tol.get(&TolKey::gate(GateId::G_VV_CGR_06)).is_none());
}

#[test]
fn every_missing_or_contradictory_field_is_refused() {
    let full = numerical_fields();
    assert!(
        ToleranceFile::parse(&file_with(&full, true)).is_ok(),
        "the complete entry loads"
    );
    for (i, (name, _)) in full.iter().enumerate() {
        let mut fields = full.clone();
        fields.remove(i);
        assert!(
            ToleranceFile::parse(&file_with(&fields, true)).is_err(),
            "missing {name} accepted"
        );
    }
    assert!(
        ToleranceFile::parse(&file_with(&full, false)).is_err(),
        "missing history accepted"
    );
    let refused: Vec<(&str, Vec<(&str, &str)>)> = vec![
        (
            "exact bound 0.5",
            vec![
                ("semantics", "\"exact\""),
                ("quantity", "\"q\""),
                ("bound", "0.5"),
            ],
        ),
        (
            "exact bound 1",
            vec![
                ("semantics", "\"exact\""),
                ("quantity", "\"q\""),
                ("bound", "1"),
            ],
        ),
        (
            "exact without bound",
            vec![("semantics", "\"exact\""), ("quantity", "\"q\"")],
        ),
        (
            "statistical without accept_max_honest_failures",
            vec![("semantics", "\"statistical\""), ("oc_record", "\"oc\"")],
        ),
        (
            "statistical without oc_record",
            vec![
                ("semantics", "\"statistical\""),
                ("accept_max_honest_failures", "2"),
            ],
        ),
        (
            "statistical with a negative count",
            vec![
                ("semantics", "\"statistical\""),
                ("accept_max_honest_failures", "-1"),
                ("oc_record", "\"oc\""),
            ],
        ),
        (
            "unknown semantics",
            vec![("semantics", "\"fuzzy\""), ("quantity", "\"q\"")],
        ),
    ];
    for (why, fields) in refused {
        assert!(
            ToleranceFile::parse(&file_with(&fields, true)).is_err(),
            "{why} accepted"
        );
    }
    let tweak = |name: &str, value: &'static str| {
        let mut f = numerical_fields();
        for slot in &mut f {
            if slot.0 == name {
                slot.1 = value;
            }
        }
        f
    };
    for (why, fields) in [
        (
            "bound below the honest residual",
            tweak("honest_residual", "0.3"),
        ),
        (
            "bound above the planted residual",
            tweak("planted_residual", "0.1"),
        ),
        (
            "bound within a decade of the enclosure",
            tweak("error_enclosure", "0.05"),
        ),
        ("wrong margin class", tweak("margin_class", "\"wide\"")),
        ("non-positive bound", tweak("bound", "0.0")),
        ("unknown margin class", tweak("margin_class", "\"medium\"")),
    ] {
        assert!(
            ToleranceFile::parse(&file_with(&fields, true)).is_err(),
            "{why} accepted"
        );
    }
    let with_floor = |floor: &'static str, evidence: Option<&'static str>| {
        let mut f = numerical_fields();
        f.push(("detection_floor", floor));
        if let Some(e) = evidence {
            f.push(("floor_evidence", e));
        }
        f
    };
    assert!(
        ToleranceFile::parse(&file_with(&with_floor("0.22", Some("\"t.rs\"")), true)).is_ok(),
        "a floor one sweep step above the bound loads"
    );
    for (why, fields) in [
        ("floor without evidence", with_floor("0.22", None)),
        (
            "floor with empty evidence",
            with_floor("0.22", Some("\"\"")),
        ),
        ("floor at the bound", with_floor("0.2", Some("\"t.rs\""))),
        (
            "floor below the bound",
            with_floor("0.18", Some("\"t.rs\"")),
        ),
        (
            "floor coarser than 1.1 bounds",
            with_floor("0.4", Some("\"t.rs\"")),
        ),
        ("evidence without floor", {
            let mut f = numerical_fields();
            f.push(("floor_evidence", "\"t.rs\""));
            f
        }),
    ] {
        assert!(
            ToleranceFile::parse(&file_with(&fields, true)).is_err(),
            "{why} accepted"
        );
    }
    let exact_floor = vec![
        ("semantics", "\"exact\""),
        ("quantity", "\"q\""),
        ("bound", "0"),
        ("detection_floor", "0.22"),
        ("floor_evidence", "\"t.rs\""),
    ];
    assert!(
        ToleranceFile::parse(&file_with(&exact_floor, true)).is_err(),
        "a floor on an exact entry accepted"
    );
    let fw_history = file_with(&numerical_fields(), false)
        + "history = [{ change = \"initial\", phase = \"M0\", bead = \"FW-60.01\", evidence = \"e\" }]\n";
    assert!(
        ToleranceFile::parse(&fw_history).is_ok(),
        "an FW bead in history refused"
    );
    let mut extra = numerical_fields();
    extra.push(("note", "\"x\""));
    assert!(
        ToleranceFile::parse(&file_with(&extra, true)).is_err(),
        "unknown field accepted"
    );
    for bad_history in [
        "history = []\n",
        "history = [{ change = \"initial\", phase = \"M0\", bead = \"bd-58\", evidence = \"e\" }]\n",
        "history = [{ change = \"initial\", phase = \"M0\", bead = \"BD-058.03\" }]\n",
        "history = [{ change = \"initial\", phase = \"M0\", bead = \"BD-058.03\", evidence = \"e\", by = \"x\" }]\n",
    ] {
        let text = file_with(&numerical_fields(), false) + bad_history;
        assert!(
            ToleranceFile::parse(&text).is_err(),
            "history `{bad_history}` accepted"
        );
    }
    let no_schema =
        file_with(&numerical_fields(), true).replacen(&format!("schema = \"{SCHEMA}\"\n"), "", 1);
    assert!(
        ToleranceFile::parse(&no_schema).is_err(),
        "missing schema accepted"
    );
    let unknown_gate = file_with(&numerical_fields(), true).replace("G-VV-CG1-02", "G-VV-CG1-99");
    assert!(
        ToleranceFile::parse(&unknown_gate).is_err(),
        "unknown gate accepted"
    );
    let dup = file_with(&numerical_fields(), true)
        + &file_with(&numerical_fields(), true).replacen(
            &format!("schema = \"{SCHEMA}\"\n"),
            "",
            1,
        );
    assert!(
        ToleranceFile::parse(&dup).is_err(),
        "duplicate table accepted"
    );
    // The TOML reader accepts `[[...]]` for journey files; the tolerance file still refuses it.
    let array = file_with(&numerical_fields(), true).replacen(
        "[gate.\"G-VV-CG1-02\"]",
        "[[gate.\"G-VV-CG1-02\"]]",
        1,
    );
    assert_ne!(array, file_with(&numerical_fields(), true));
    assert!(
        ToleranceFile::parse(&array).is_err(),
        "an array of tables accepted"
    );
}

fn text(rng: &mut Rng) -> String {
    const POOL: [&str; 10] = [
        "q",
        "range",
        "ν_e",
        "a \"quoted\" part",
        "back\\slash",
        "#hash",
        "[br]",
        "{c}",
        "x y",
        "tab\t",
    ];
    let n = rng.inclusive(1, 3);
    (0..n)
        .map(|_| POOL[rng.below(POOL.len() as u64) as usize])
        .collect::<Vec<_>>()
        .join("_")
}

fn decade(rng: &mut Rng, lo: f64, hi: f64) -> f64 {
    10_f64.powf(rng.unit_range(lo, hi))
}

fn entry(rng: &mut Rng) -> TolEntry {
    let semantics = match rng.below(3) {
        0 => Semantics::Exact {
            quantity: text(rng),
        },
        1 => {
            let error_enclosure = decade(rng, -15.0, -6.0);
            let bound = error_enclosure * decade(rng, 1.0, 6.0);
            let honest_residual = bound * rng.unit_range(0.0, 1.0);
            let planted_residual = bound * (1.0 + decade(rng, -2.0, 3.0));
            Semantics::Numerical {
                quantity: text(rng),
                bound,
                error_enclosure,
                honest_residual,
                planted_residual,
                margin_class: MarginClass::classify(
                    bound,
                    error_enclosure,
                    honest_residual,
                    planted_residual,
                ),
                detection_floor: (rng.below(2) == 0).then(|| DetectionFloor {
                    magnitude: bound * rng.unit_range(1.0 + 1e-9, 1.1),
                    evidence: text(rng),
                }),
            }
        }
        _ => Semantics::Statistical {
            accept_max_honest_failures: rng.below(1_000),
            oc_record: text(rng),
        },
    };
    let rows = rng.inclusive(1, 3);
    let history = (0..rows)
        .map(|_| HistoryRow {
            change: text(rng),
            phase: format!("M{}", rng.below(6)),
            bead: if rng.below(2) == 0 {
                format!("BD-{}", rng.inclusive(1, 999))
            } else {
                format!(
                    "BD-{:03}.{:02}",
                    rng.inclusive(1, 999),
                    rng.inclusive(1, 20)
                )
            },
            evidence: text(rng),
        })
        .collect();
    TolEntry { semantics, history }
}

#[test]
fn a_rendered_file_reads_back_equal() {
    const ARMS: [&str; 4] = ["a", "honest-1", "t-ladder", "x9"];
    let mut log = Log::new("bd058_03_round_trip.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let mut file = ToleranceFile::default();
        for _ in 0..rng.inclusive(1, 6) {
            let gate = GateId::ALL[rng.below(GateId::ALL.len() as u64) as usize];
            let arm =
                (rng.below(2) == 0).then(|| ARMS[rng.below(ARMS.len() as u64) as usize].to_owned());
            file.insert(gate, arm, entry(&mut rng));
        }
        let rendered = file.render();
        let back = ToleranceFile::parse(&rendered).unwrap_or_else(|e| {
            panic!("stage tolerances/round-trip/{i}: seed {seed} refused: {e}\n{rendered}")
        });
        assert_eq!(
            back, file,
            "stage tolerances/round-trip/{i}: seed {seed}\n{rendered}"
        );
        log.push(
            LogLine::check(
                "BD-058.03",
                format!("tolerances/round-trip/{i}"),
                log.started,
            )
            .input("seed", seed_input(seed))
            .input("rendered", b3(rendered.as_bytes()))
            .extra("entries", file.entries().count().to_string()),
        );
    }
    log.finish();
}

#[test]
fn a_gate_test_with_a_literal_bound_is_flagged() {
    let bound = ToleranceFile::committed()
        .expect("committed")
        .get(&TolKey::gate(GateId::G_VV_CG1_02))
        .expect("CG1-02")
        .bound();
    let planted = "fn t() {\n    let r = residual();\n    assert!(r <= 0.2, \"bound 0.2\");\n    let tol = 0.2;\n    \
                   assert!(1e-9 > r);\n}\n";
    let findings = literal_bounds(planted, &[bound]);
    let rules: Vec<(usize, LintRule)> = findings.iter().map(|f| (f.line, f.rule)).collect();
    assert!(
        rules.contains(&(3, LintRule::FloatComparison)),
        "{findings:?}"
    );
    assert!(
        rules.contains(&(3, LintRule::RegisteredBound)),
        "{findings:?}"
    );
    assert!(
        rules.contains(&(4, LintRule::RegisteredBound)),
        "{findings:?}"
    );
    assert!(
        rules.contains(&(5, LintRule::FloatComparison)),
        "{findings:?}"
    );
    assert!(
        findings.iter().all(|f| f.line != 3 || f.column < 25),
        "the string literal is not code: {findings:?}"
    );
    let honest = "fn t(tol: &ToleranceFile) {\n    // the old literal 0.2 lives only in this comment\n    \
                  let b = tol.get(&KEY).unwrap().bound();\n    assert!(!exceeds(r, b), \"r <= 0.2\");\n    \
                  let v: Vec<u8> = Vec::<u8>::new();\n    let x = a << 2;\n}\n";
    assert_eq!(literal_bounds(honest, &[bound]), Vec::new());
    let mut log = Log::new("bd058_03_lint.jsonl");
    for f in &findings {
        log.push(
            LogLine::check(
                "BD-058.03",
                format!("tolerances/lint/{}", f.rule.slug()),
                log.started,
            )
            .outcome("FAIL")
            .input("source", b3(planted.as_bytes()))
            .extra("line", f.line.to_string())
            .extra("literal", json_str(&f.literal))
            .extra("expected", json_str("flagged")),
        );
    }
    log.finish();
}

#[test]
fn fchem_vv_gate_tests_hold_no_literal_bound() {
    let tol = ToleranceFile::committed().expect("committed");
    let bounds: Vec<f64> = tol.entries().map(|(_, _, e)| e.bound()).collect();
    let sources = [
        ("tests/cg1_02.rs", include_str!("cg1_02.rs")),
        ("tests/cgr_06.rs", include_str!("cgr_06.rs")),
        ("tests/asymptotic.rs", include_str!("asymptotic.rs")),
        ("tests/liveness.rs", include_str!("liveness.rs")),
    ];
    let mut log = Log::new("bd058_03_lint_clean.jsonl");
    for (file, src) in sources {
        let findings = literal_bounds(src, &bounds);
        assert!(findings.is_empty(), "{file}: {findings:?}");
        log.push(
            LogLine::check(
                "BD-058.03",
                format!("tolerances/lint-clean/{file}"),
                log.started,
            )
            .input("source", b3(src.as_bytes()))
            .extra("findings", "0".into()),
        );
    }
    log.finish();
    assert!(!exceeds(
        0.0,
        tol.get(&TolKey::gate(GateId::G_VV_CGR_06))
            .expect("CGR-06")
            .bound()
    ));
}
