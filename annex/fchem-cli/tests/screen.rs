//! FW-77.01: `fchem screen melting` through the binary. Every reference temperature here is synthetic.

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_elements::Rational;
use run::{Ran, assert_valid, fchem};

const PARITY: &str = include_str!("../../fchem-rung-meso/tests/data/melting_neighbour_parity.tsv");
const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const EXAMPLE: [&str; 5] = [
    "acid:14",
    "--reference",
    "acid:12=317",
    "--reference",
    "acid:16=336",
];

fn melting(args: &[&str]) -> Ran {
    fchem(&[&["screen", "melting"], args].concat())
}

fn exact(text: &str) -> f64 {
    let value: Rational = text.parse().unwrap();
    value.numerator() as f64 / value.denominator() as f64
}

/// What an answer lacks. Each result must say how wrong the rule has been and what a reference error would do.
fn gap(payload: &Value) -> Option<String> {
    let all = [
        "tm_K",
        "tm_K_exact",
        "if_references_are_off.by_K",
        "if_references_are_off.exact_lo",
        "if_references_are_off.exact_hi",
        "method",
        "exploratory",
        "references",
        "worst_past_error_K",
        "past_errors",
        "exposure",
        "rule.blake3",
        "limitations",
    ];
    if let Some(path) = all.iter().find(|path| payload.at(path).is_none()) {
        return Some(format!("{path} is missing"));
    }
    let Some(past) = payload.get("past_errors").and_then(Value::as_array) else {
        return Some("past_errors is not a list".to_owned());
    };
    past.iter()
        .find(|panel| {
            [
                "panel",
                "setup",
                "compared_with",
                "mean_abs_error_K",
                "worst_K",
                "within_K",
                "placed_like_these",
                "hits",
                "of",
                "missed_this_structure",
            ]
            .iter()
            .any(|key| panel.get(key).is_none())
        })
        .map(|panel| format!("an incomplete past error: {panel:?}"))
        .or_else(|| past.is_empty().then(|| "past_errors is empty".to_owned()))
}

/// The 59 structures of the FW-73 record, each with the same synthetic library, against the Python comparator.
#[test]
fn every_recorded_structure_agrees_with_the_python_comparator() {
    let (mut answered, mut refused, mut failures) = (0, 0, Vec::new());
    let mut lines = Vec::new();
    for row in PARITY.lines() {
        let fields: Vec<&str> = row.split('\t').collect();
        let &[
            "library-exploratory",
            "scatter",
            target,
            references,
            used,
            tm,
            low,
            high,
        ] = fields.as_slice()
        else {
            continue;
        };
        // The program refuses a target among its own references, so leave it out. The library test covers passing it.
        let suffix = target.trim_start_matches('C');
        let given: Vec<String> = references
            .split(',')
            .filter_map(|entry| entry.split_once('='))
            .map(|(n, t)| (format!("{}{suffix}", "C".repeat(n.parse().unwrap())), t))
            .filter(|(smiles, _)| smiles != target)
            .map(|(smiles, t)| format!("{smiles}={t}"))
            .collect();
        let mut args = vec![target, "--exploratory"];
        for reference in &given {
            args.extend(["--reference", reference]);
        }
        let ran = melting(&args);
        let mut detail = format!(
            "\"structure\":{},\"python\":{}",
            json::string(target),
            json::string(if used == "refused" { used } else { tm })
        );
        let same = if used == "refused" {
            refused += 1;
            ran.exit == 2 && ran.code() == OUTSIDE
        } else {
            answered += 1;
            let worst = [
                ("payload.if_references_are_off.exact_lo", low),
                ("payload.tm_K_exact", tm),
                ("payload.if_references_are_off.exact_hi", high),
            ]
            .map(|(path, expected)| {
                let expected: f64 = expected.parse().unwrap();
                ran.text(path)
                    .map_or(f64::INFINITY, |got| (exact(got) - expected).abs())
            })
            .into_iter()
            .fold(0.0, f64::max);
            detail += &format!(",\"difference_K\":{worst:e}");
            let payload = ran.payload();
            ran.exit == 0 && worst < 1e-9 && gap(payload).is_none()
        };
        let digest = json::string(ran.text("inputs_blake3").unwrap());
        common::Line {
            bead: "FW-77.01",
            stage: "parity",
            detail,
            inputs: format!("{{\"arguments\":{digest}}}"),
            outcome: if same { "PASS" } else { "FAIL" },
            refusal: ran.text("refusal.code"),
            git_rev: ran.text("git_rev"),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        if !same {
            failures.push(ran.line.clone());
        }
        lines.push(ran.line);
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!((answered, refused), (46, 13));
    assert_valid(&lines);
}

#[test]
fn an_answer_says_how_wrong_it_may_be() {
    let ran = melting(&EXAMPLE);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    assert_eq!(ran.envelope.get("admitted"), Some(&Value::Bool(false)));
    let payload = ran.payload();
    assert_eq!(gap(payload), None);
    for expected in [
        "\"tm_K\":327.53,",
        "\"lo_K\":327.02,\"hi_K\":328.03",
        "\"worst_past_error_K\":5.03,\"past_errors\":[{\"panel\":\"even_two\",",
        "\"placed_like_these\":true,\"mean_abs_error_K\":1.45,\"worst_K\":5.03,\"within_K\":3.00,\"hits\":18,\"of\":20",
        "\"of\":20,\"scored_this_structure\":true,\"missed_this_structure\":false}]",
        "They do not bound the error here.",
        "\"role\":\"CRYSTAL:even\"",
        "not a measurement",
    ] {
        assert!(ran.line.contains(expected), "{expected}: {}", ran.line);
    }

    // The planted defect: an answer without its error band.
    for dropped in ["past_errors", "worst_past_error_K", "if_references_are_off"] {
        let Value::Object(mut fields) = payload.clone() else {
            panic!("{payload:?}");
        };
        fields.retain(|(key, _)| key != dropped);
        let found = gap(&Value::Object(fields)).unwrap();
        assert!(found.contains(dropped), "{found}");
    }

    // One of the two structures the rule got wrong by more than 3 K.
    let missed = melting(&[
        "OC(=O)CCCCC",
        "--reference",
        "acid:8=289",
        "--reference",
        "acid:10=304",
    ]);
    assert!(
        missed.line.contains("\"missed_this_structure\":true"),
        "{}",
        missed.line
    );
    // One reference has a worse record than two, and the study did not name its misses.
    let single = melting(&EXAMPLE[..3]);
    for expected in [
        "\"method\":\"one neighbour, fixed offset\"",
        "\"worst_past_error_K\":5.95,\"past_errors\":[{\"panel\":\"even_ends_one_bradley\",",
        "\"mean_abs_error_K\":1.89,\"worst_K\":4.95,\"within_K\":3.00,\"hits\":17,\"of\":20",
        "\"scored_this_structure\":true,\"missed_this_structure\":null},",
    ] {
        assert!(
            single.line.contains(expected),
            "{expected}: {}",
            single.line
        );
    }
    assert!(!single.line.contains("may be too low"), "{}", single.line);
    // Two references on one side, 4 and 6 carbons away. The study's record for that distance is the worst one.
    let far = melting(&[
        "alcohol:10",
        "--reference",
        "alcohol:14=311",
        "--reference",
        "alcohol:16=322",
    ]);
    for expected in [
        "\"tm_K\":282.50,",
        "\"worst_past_error_K\":5.57",
        "\"panel\":\"even_4_away\",\"setup\":\"acids and alcohols together, two references, 4 and 6 carbons longer\",\"compared_with\":\"WebBook\",\"placed_like_these\":true,\"mean_abs_error_K\":3.16",
    ] {
        assert!(far.line.contains(expected), "{expected}: {}", far.line);
    }
    // That record missed this very structure. The pooled one did not.
    for (flag, count) in [
        ("\"missed_this_structure\":true", 1),
        ("\"missed_this_structure\":false", 5),
        ("\"placed_like_these\":true", 4),
        ("\"placed_like_these\":false", 2),
    ] {
        assert_eq!(
            far.line.matches(flag).count(),
            count,
            "{flag}: {}",
            far.line
        );
    }
    // 6 and 8 carbons away is further than the study went, and the answer says so.
    let farther = melting(&[
        "acid:6",
        "--reference",
        "acid:12=317",
        "--reference",
        "acid:14=327",
    ]);
    for expected in [
        "\"tm_K\":264.23,",
        "\"worst_past_error_K\":5.57",
        "may be too low",
    ] {
        assert!(
            farther.line.contains(expected),
            "{expected}: {}",
            farther.line
        );
    }
    assert!(
        !farther.line.contains("\"placed_like_these\":true"),
        "{}",
        farther.line
    );
    // The study did use an alkane 4 carbons shorter, but only for C24. The answer must not deny that.
    let other_parity = melting(&["alkane:21", "--exploratory", "--reference", "alkane:17=295"]);
    let honest = "None of the listed comparisons scored a chain of this family and parity from references on this side";
    assert!(other_parity.line.contains(honest), "{}", other_parity.line);
    // The C21 alcohol is not in the exposure list. Odd alcohols were scored on C7, C11, C15 and C19.
    let odd = [
        "alcohol:21",
        "--exploratory",
        "--reference",
        "alcohol:19=334",
    ];
    let unscored = melting(&odd);
    for expected in [
        "\"panel\":\"odd_alcohol_one_bradley\"",
        "\"scored_this_structure\":false,\"missed_this_structure\":false",
        "\"exposure\":null",
        "\"exploratory\":true",
        "does not show that its melting temperature was unknown",
    ] {
        assert!(
            unscored.line.contains(expected),
            "{expected}: {}",
            unscored.line
        );
    }
    assert_valid(&[
        ran.line,
        missed.line,
        single.line,
        far.line,
        farther.line,
        unscored.line,
    ]);
}

#[test]
fn more_than_two_references_leave_the_choice_to_the_rule() {
    let given = [
        "acid:8=290",
        "acid:10=305",
        "acid:12=317",
        "acid:16=336",
        "acid:18=343",
    ];
    let mut args = vec!["acid:14"];
    for reference in &given {
        args.extend(["--reference", reference]);
    }
    let chosen = melting(&args);
    let pair = melting(&EXAMPLE);
    assert_eq!(
        chosen.text("payload.tm_K_exact"),
        pair.text("payload.tm_K_exact")
    );
    let unused = "\"references_not_used\":[\"acid C8\",\"acid C10\",\"acid C18\"]";
    assert!(chosen.line.contains(unused), "{}", chosen.line);

    // The target's own temperature is refused here too, not passed over in silence.
    args.extend(["--reference", "CCCCCCCCCCCCCC(=O)O=327"]);
    let own = melting(&args);
    assert_eq!((own.exit, own.code()), (2, OUTSIDE));
    assert!(own.line.contains("its own reference"), "{}", own.line);
}

/// fc-bd-001-8am6u: a reference temperature typed with its unit got only the usage line. It is now told what to write,
/// and that command is read.
#[test]
fn a_temperature_typed_with_its_unit_is_told_what_to_write() {
    let kelvin = "Leave the unit out: the temperature is in kelvin.";
    let celsius = "The temperature is in kelvin: 44 °C is 317.15 K.";
    let mut lines = Vec::new();
    for (typed, said, meant) in [
        ("317K", kelvin, "317"),
        ("317 K", kelvin, "317"),
        ("44C", celsius, "317.15"),
        ("44 °C", celsius, "317.15"),
    ] {
        let with = |value: &str| {
            let reference = format!("acid:12={value}");
            melting(&[
                "acid:14",
                "--reference",
                reference.as_str(),
                "--reference",
                "acid:16=336",
            ])
        };
        let ran = with(typed);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        let what = format!("--reference acid:12={typed}: {typed:?} is not a plain decimal number");
        assert_eq!(ran.text("refusal.what"), Some(&what[..]), "{}", ran.line);
        let write = format!("{said} Write --reference acid:12={meant}. Usage: ");
        let fix = ran.text("refusal.fix").unwrap_or_default();
        assert!(fix.starts_with(&write), "{}", ran.line);
        let read = with(meant);
        assert_eq!(read.exit, 0, "{}", read.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn bad_questions_are_refused_by_kind() {
    let reference = ["--reference", "acid:12=317"];
    let mut lines = Vec::new();
    for (args, exit, code) in [
        // Outside the rule.
        (vec!["acid:15", "--reference", "acid:13=315"], 2, OUTSIDE),
        (vec!["acid:14", "--reference", "acid:14=327"], 2, OUTSIDE),
        (vec!["acid:14", "--reference", "acid:12=44"], 2, OUTSIDE),
        (vec!["acid:14"], 2, OUTSIDE),
        (
            vec!["alkane:14", "--reference", "alkane:12=263"],
            2,
            OUTSIDE,
        ),
        (vec!["CC(=O)CCCCC"], 2, OUTSIDE),
        (vec!["acid:999"], 2, OUTSIDE),
        // Not a molecule.
        (vec!["tetradecanoic"], 2, "FCHEM-IO-SMILES-SYNTAX"),
        (vec!["C(C)(C)(C)(C)C"], 2, "FCHEM-IO-SMILES-VALENCE"),
        // Not a command.
        (vec![], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["acid:14", "--reference"], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (
            vec!["acid:14", "--reference", "acid:12"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            vec!["acid:14", "--reference", "acid:12=44C"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            [&["acid:14", "acid:16"][..], &reference].concat(),
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            [&["acid:14", "--celsius"][..], &reference].concat(),
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
    ] {
        let ran = melting(&args);
        assert_eq!(
            (ran.exit, ran.code()),
            (exit, code),
            "{args:?}: {}",
            ran.line
        );
        assert_eq!(ran.text("claim_class"), Some("Refused"), "{}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}
