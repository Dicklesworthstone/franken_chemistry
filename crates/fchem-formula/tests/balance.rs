//! BD-034.04: balance through `fs_qty::verify_conservation` with LCM-scaled rational coefficients.
//!
//! Green proves: balanced steps (molecular and functional-group urethane, a polyurethane repeat unit, multi-reaction
//! sets) certify; an unbalanced step refuses `FCHEM-ID-COMPOSITION-UNCLOSED` naming the element and the reaction;
//! rational coefficients give the certificate of their LCM-scaled primitive integers.
//! Green does NOT prove: kinetics, feasibility or admission (`Verified` is BD-050's); polymer quantities (BD-038).

mod support;

use fchem_elements::{Rational, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::conservation::{verify_reaction, verify_reaction_set};
use std::time::Instant;

fn terms(spec: &[(&str, i128, i128)]) -> Vec<(Formula, Rational)> {
    spec.iter()
        .map(|(text, n, d)| {
            (
                Formula::parse(text).unwrap(),
                Rational::new(*n, *d).unwrap(),
            )
        })
        .collect()
}

fn line(case: &str, input: &str, outcome: &str, refusal: Option<&str>, started: Instant) -> String {
    let stage = format!("formula/balance/{case}");
    support::LogLine {
        bead: "BD-034.04",
        journey: None,
        stage: &stage,
        inputs: support::input_of(input),
        outcome: support::json_str(outcome),
        refusal,
        started,
    }
    .render()
}

#[test]
fn balanced_steps_certify_and_an_unbalanced_one_names_its_element() {
    let mut lines = Vec::new();
    let honest = [
        (
            "urethane-molecular",
            "-1 C2H3NO, -1 CH4O, +1 C3H7NO2",
            terms(&[("C2H3NO", -1, 1), ("CH4O", -1, 1), ("C3H7NO2", 1, 1)]),
        ),
        (
            "urethane-functional-group",
            "-1 NCO, -1 OH, +1 NHCOO",
            terms(&[("NCO", -1, 1), ("OH", -1, 1), ("NHCOO", 1, 1)]),
        ),
        // Hexamethylene diisocyanate + 1,4-butanediol -> one polyurethane repeat unit; counts are integers by type.
        (
            "polyurethane-repeat-unit",
            "-1 OCN(CH2)6NCO, -1 HO(CH2)4OH, +1 C12H22N2O4",
            terms(&[
                ("OCN(CH2)6NCO", -1, 1),
                ("HO(CH2)4OH", -1, 1),
                ("C12H22N2O4", 1, 1),
            ]),
        ),
    ];
    for (case, input, reaction) in honest {
        let started = Instant::now();
        let certificate = verify_reaction(&reaction);
        assert!(
            certificate.is_ok(),
            "stage formula/balance/{case}: expected a certificate, got {certificate:?}"
        );
        lines.push(line(case, input, "certified", None, started));
    }
    let started = Instant::now();
    let refusal =
        verify_reaction(&terms(&[("NCO", -1, 1), ("OH", -1, 1), ("NCOO", 1, 1)])).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(
        refusal
            .reason
            .starts_with("element H does not balance in reaction-0000"),
        "{}",
        refusal.reason
    );
    lines.push(line(
        "urethane-missing-h",
        "-1 NCO, -1 OH, +1 NCOO",
        "refused: element H named",
        Some(refusal.code.as_str()),
        started,
    ));
    support::emit("bd-034.04-balance.jsonl", &lines);
}

#[test]
fn rational_coefficients_certify_as_their_lcm_scaled_primitive_integers() {
    let integer = verify_reaction(&terms(&[
        ("C6H12O6", -1, 1),
        ("O2", -6, 1),
        ("CO2", 6, 1),
        ("H2O", 6, 1),
    ]))
    .unwrap();
    // Denominators 6, 1, 1, 1 -> LCM 6.
    let sixths = verify_reaction(&terms(&[
        ("C6H12O6", -1, 6),
        ("O2", -1, 1),
        ("CO2", 1, 1),
        ("H2O", 1, 1),
    ]))
    .unwrap();
    assert_eq!(sixths, integer);
    // Mixed denominators 2 and 3 -> LCM 6; and a common integer factor 4 -> divided out.
    let mixed = verify_reaction(&terms(&[
        ("C6H12O6", -1, 2),
        ("O2", -3, 1),
        ("CO2", 3, 1),
        ("H2O", 9, 3),
    ]))
    .unwrap();
    assert_eq!(mixed, integer);
    let scaled = verify_reaction(&terms(&[
        ("C6H12O6", -4, 1),
        ("O2", -24, 1),
        ("CO2", 24, 1),
        ("H2O", 24, 1),
    ]))
    .unwrap();
    assert_eq!(scaled, integer);
}

#[test]
fn reaction_sets_share_one_basis_and_name_the_failing_reaction() {
    let combustion = terms(&[("H2", -1, 1), ("O2", -1, 2), ("H2O", 1, 1)]);
    let shift = terms(&[("CO", -1, 1), ("H2O", -1, 1), ("CO2", 1, 1), ("H2", 1, 1)]);
    let set = verify_reaction_set(&[combustion.clone(), shift.clone()]).unwrap();
    // Term order inside each reaction is irrelevant.
    let mut reversed = shift.clone();
    reversed.reverse();
    assert_eq!(
        verify_reaction_set(&[combustion.clone(), reversed]).unwrap(),
        set
    );
    // A one-reaction set is the single-reaction verifier.
    assert_eq!(
        verify_reaction_set(std::slice::from_ref(&combustion)).unwrap(),
        verify_reaction(&combustion).unwrap()
    );

    let broken = terms(&[("CO", -1, 1), ("H2O", -1, 1), ("CO2", 1, 1)]);
    let refusal = verify_reaction_set(&[combustion, broken]).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(
        refusal
            .reason
            .starts_with("element H does not balance in reaction-0001"),
        "{}",
        refusal.reason
    );

    let empty: [Vec<(Formula, Rational)>; 0] = [];
    assert_eq!(
        verify_reaction_set(&empty).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );
}

#[test]
fn charge_balance_is_checked_alongside_element_balance() {
    verify_reaction(&terms(&[("Ag+", -1, 1), ("Cl-", -1, 1), ("AgCl", 1, 1)])).unwrap();
    let refusal =
        verify_reaction(&terms(&[("Ag+", -1, 1), ("Cl", -1, 1), ("AgCl", 1, 1)])).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(refusal.reason.contains("charge"), "{}", refusal.reason);
}
