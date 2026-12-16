//! BD-034.01 (the §13.2 grammar) and BD-034.02 (typed refusals, never partial), one logged case per construct.
//!
//! Green proves: each listed construct parses to exactly the stated atom map and charge (the whole map is compared, so
//! no stray atom passes), and each listed defect refuses with its stated code and no value.
//! Green does NOT prove: that every grammar-valid string parses (the round-trip property in tests/properties.rs covers
//! generated ones), or anything about a molecule's structure or existence.

mod support;

use fchem_elements::{Element, RefusalCode};
use fchem_formula::{Atom, Formula};
use std::collections::BTreeMap;
use std::time::Instant;

type Expected = Result<(Vec<(&'static str, Option<u16>, i128)>, i128), RefusalCode>;

fn atoms(spec: &[(&str, Option<u16>, i128)]) -> BTreeMap<Atom, i128> {
    spec.iter()
        .map(|(symbol, isotope, count)| {
            (
                Atom {
                    element: Element::parse(symbol).unwrap(),
                    isotope: *isotope,
                },
                *count,
            )
        })
        .collect()
}

fn run(bead: &str, file: &str, cases: Vec<(&str, String, Expected)>) {
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (name, input, expected) in cases {
        let started = Instant::now();
        let observed = Formula::parse(&input);
        let ok = match (&observed, &expected) {
            (Ok(formula), Ok((spec, charge))) => {
                *formula.atoms() == atoms(spec) && formula.charge() == *charge
            }
            (Err(refusal), Err(code)) => refusal.code == *code,
            _ => false,
        };
        let outcome = match &observed {
            Ok(formula) => format!(
                "{{\"canonical\":{}}}",
                support::json_str(&formula.canonical())
            ),
            Err(refusal) => format!("{{\"refused\":{}}}", support::json_str(&refusal.reason)),
        };
        let stage = format!("formula/parse/{name}");
        lines.push(
            support::LogLine {
                bead,
                journey: None,
                stage: &stage,
                inputs: support::input_of(&input),
                outcome,
                refusal: observed.as_ref().err().map(|r| r.code.as_str()),
                started,
            }
            .render(),
        );
        if !ok {
            failures.push(format!(
                "stage {stage}: input {input:?} expected {expected:?}, observed {observed:?}"
            ));
        }
    }
    support::emit(file, &lines);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn every_grammar_construct_parses_to_its_exact_counts_and_charge() {
    run(
        "BD-034.01",
        "bd-034.01-grammar.jsonl",
        vec![
            (
                "plain",
                "H2O".into(),
                Ok((vec![("H", None, 2), ("O", None, 1)], 0)),
            ),
            (
                // A zero inside or at the end of a count is a digit like any other (FW-58.03 refuses only a leading one).
                "zero-digits-inside-counts",
                "C10H20(OH)10".into(),
                Ok((vec![("C", None, 10), ("H", None, 30), ("O", None, 10)], 0)),
            ),
            (
                "paren-group",
                "Ca(OH)2".into(),
                Ok((vec![("Ca", None, 1), ("O", None, 2), ("H", None, 2)], 0)),
            ),
            (
                "bracket-group-count-then-charge",
                "[Cu(NH3)4]2+".into(),
                Ok((vec![("Cu", None, 2), ("N", None, 8), ("H", None, 24)], 1)),
            ),
            (
                "bracket-group-charge-digits",
                "[Cu(NH3)4]+2".into(),
                Ok((vec![("Cu", None, 1), ("N", None, 4), ("H", None, 12)], 2)),
            ),
            (
                "hydrate",
                "CuSO4·5H2O".into(),
                Ok((
                    vec![
                        ("Cu", None, 1),
                        ("S", None, 1),
                        ("O", None, 9),
                        ("H", None, 10),
                    ],
                    0,
                )),
            ),
            (
                "isotope-label",
                "[2]H2O".into(),
                Ok((vec![("H", Some(2), 2), ("O", None, 1)], 0)),
            ),
            (
                "sign-first-charge",
                "SO4-2".into(),
                Ok((vec![("S", None, 1), ("O", None, 4)], -2)),
            ),
            (
                "count-then-unit-charge",
                "SO42-".into(),
                Ok((vec![("S", None, 1), ("O", None, 42)], -1)),
            ),
            (
                "charged-hydrate-parts",
                "SO4-2·2NH4+".into(),
                Ok((
                    vec![
                        ("S", None, 1),
                        ("O", None, 4),
                        ("N", None, 2),
                        ("H", None, 8),
                    ],
                    0,
                )),
            ),
            (
                "nested-mixed-groups",
                "K4[Fe(CN)6]".into(),
                Ok((
                    vec![
                        ("K", None, 4),
                        ("Fe", None, 1),
                        ("C", None, 6),
                        ("N", None, 6),
                    ],
                    0,
                )),
            ),
        ],
    );
}

#[test]
fn every_listed_defect_refuses_with_its_code_and_no_value() {
    let beyond = i128::MAX as u128 + 1;
    run(
        "BD-034.02",
        "bd-034.02-refusals.jsonl",
        vec![
            (
                "decimal-count",
                "Fe0.95O".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "unclosed-bracket",
                "Ca(OH2".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "mismatched-bracket",
                "[Cu(NH3)4)".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            ("zero-count", "H0".into(), Err(RefusalCode::FormulaSyntax)),
            // FW-58.03: the differential check found these read as C2, H2 and two OH groups; fchem-xcheck refuses them.
            ("leading-zero-count", "C02".into(), Err(RefusalCode::FormulaSyntax)),
            ("leading-zero-count-hydrogen", "H02".into(), Err(RefusalCode::FormulaSyntax)),
            ("leading-zero-group-count", "Ca(OH)02".into(), Err(RefusalCode::FormulaSyntax)),
            ("leading-zero-hydrate-multiplier", "CuSO4·05H2O".into(), Err(RefusalCode::FormulaSyntax)),
            (
                "zero-group-count",
                "(OH)0".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "isotope-without-symbol",
                "[2]2".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "leading-count",
                "2H2O".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "trailing-dot",
                "H2O·".into(),
                Err(RefusalCode::FormulaSyntax),
            ),
            (
                "unknown-symbol",
                "Xx2O".into(),
                Err(RefusalCode::UnknownElement),
            ),
            (
                "deuterium-symbol",
                "D2O".into(),
                Err(RefusalCode::UnknownElement),
            ),
            (
                "count-overflow",
                format!("H{beyond}"),
                Err(RefusalCode::Overflow),
            ),
            (
                "nested-count-overflow",
                format!("(H{})2", i128::MAX),
                Err(RefusalCode::Overflow),
            ),
            (
                "hydrate-count-overflow",
                format!("H·{}H2", i128::MAX),
                Err(RefusalCode::Overflow),
            ),
        ],
    );
}
