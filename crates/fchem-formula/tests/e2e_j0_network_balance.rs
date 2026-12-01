//! BD-034.08: `J0-network` (J-B-01) stoichiometry stage: ingredient formulas parsed, the urethane step balanced, and
//! the verdict, counts and interval molar masses logged.
//!
//! BD-018's `data/journeys/j-b-01-network/` does not exist yet and the plan names no molecules (§39.11 [U]), so the
//! ingredients are stand-ins chosen here and written as grouped formulas: 1,4-butanediol (diol), trimethylolpropane
//! (triol) and hexamethylene diisocyanate (diisocyanate). Until BD-018 lands, "reads the journey fixture" and "validated
//! against BD-018's log schema" are NOT met. Log lines carry colour null and grants [] (admission is BD-050's).
//! Green proves: the three ingredients parse to the stated counts; the diol and triol urethane steps balance at
//! functional-group and repeat-unit level; a PD-13-style product (one H short) is logged as a refusal naming H.

mod support;

use fchem_elements::molar_mass::{MolarMassUnit, molar_mass};
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Rational, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::conservation::{verify_reaction, verify_reaction_set};
use std::time::Instant;

fn line(input: &str, outcome: String, refusal: Option<&str>, started: Instant) -> String {
    support::LogLine {
        bead: "BD-034.08",
        journey: Some("J-B-01"),
        stage: "stoichiometry",
        inputs: support::input_of(input),
        outcome,
        refusal,
        started,
    }
    .render()
}

fn reaction(spec: &[(&str, i128)]) -> Vec<(Formula, Rational)> {
    spec.iter()
        .map(|(t, n)| (Formula::parse(t).unwrap(), Rational::integer(*n)))
        .collect()
}

#[test]
fn j0_network_stoichiometry_parses_ingredients_and_logs_the_urethane_balance() {
    let table = AtomicWeightTable::pinned().unwrap();
    let mut lines = Vec::new();
    let ingredients = [
        ("diol", "HO(CH2)4OH", "C4H10O2"),
        ("triol", "CH3CH2C(CH2OH)3", "C6H14O3"),
        ("diisocyanate", "OCN(CH2)6NCO", "C8H12N2O2"),
    ];
    for (role, written, flat) in ingredients {
        let started = Instant::now();
        let formula = Formula::parse(written).unwrap_or_else(|e| {
            panic!("stage stoichiometry, {role} {written}: expected a formula, got {e}")
        });
        assert_eq!(formula, Formula::parse(flat).unwrap(), "{role}");
        let mass = molar_mass(
            table,
            &formula.neutral_element_counts().unwrap(),
            MolarMassUnit::GramPerMole,
        )
        .unwrap();
        lines.push(line(
            written,
            format!(
                "{{\"role\":{},\"canonical\":{},\"formula_id\":{},\"molar_mass_g_per_mol\":{}}}",
                support::json_str(role),
                support::json_str(&formula.canonical()),
                support::json_str(&formula.id().display()),
                support::json_str(&mass.exact().to_string())
            ),
            None,
            started,
        ));
    }

    // The urethane step at functional-group level, and the linear (diol) and crosslink (triol) repeat units.
    let steps = [
        (
            "functional-group",
            vec![("NCO", -1), ("OH", -1), ("NHCOO", 1)],
        ),
        (
            "diol-repeat-unit",
            vec![("OCN(CH2)6NCO", -1), ("HO(CH2)4OH", -1), ("C12H22N2O4", 1)],
        ),
        // Three diisocyanates cap one triol: C6H14O3 + 3 C8H12N2O2 -> C30H50N6O9.
        (
            "triol-crosslink",
            vec![
                ("CH3CH2C(CH2OH)3", -1),
                ("OCN(CH2)6NCO", -3),
                ("C30H50N6O9", 1),
            ],
        ),
    ];
    let mut set = Vec::new();
    for (name, spec) in &steps {
        let started = Instant::now();
        let terms = reaction(spec);
        let certificate = verify_reaction(&terms).unwrap_or_else(|e| {
            panic!("stage stoichiometry, step {name}: expected a certificate, got {e}")
        });
        lines.push(line(
            &format!("{name}: {spec:?}"),
            format!(
                "{{\"verdict\":\"certified\",\"certificate\":{}}}",
                support::json_str(&certificate.identity().to_hex())
            ),
            None,
            started,
        ));
        set.push(terms);
    }
    let started = Instant::now();
    let joint = verify_reaction_set(&set).unwrap();
    lines.push(line(
        "all three steps as one reaction set",
        format!(
            "{{\"verdict\":\"certified\",\"certificate\":{}}}",
            support::json_str(&joint.identity().to_hex())
        ),
        None,
        started,
    ));

    // PD-13-style defect: the diol repeat unit written one H short.
    let started = Instant::now();
    let refusal = verify_reaction(&reaction(&[
        ("OCN(CH2)6NCO", -1),
        ("HO(CH2)4OH", -1),
        ("C12H21N2O4", 1),
    ]))
    .unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(
        refusal.reason.starts_with("element H does not balance"),
        "{}",
        refusal.reason
    );
    lines.push(line(
        "diol-repeat-unit one H short",
        format!(
            "{{\"verdict\":\"refused\",\"reason\":{}}}",
            support::json_str(&refusal.reason)
        ),
        Some(refusal.code.as_str()),
        started,
    ));
    let digest = support::emit("bd-034.08-e2e-j0-network-balance.jsonl", &lines);
    assert_eq!(digest.len(), 64);
}
