//! BD-032.08: `J0-network` (J-B-01) stoichiometry stage, interval molar masses over element-count vectors.
//!
//! BD-018's `data/journeys/j-b-01-network/` does not exist yet, and the plan does not name the molecules (§39.11 [U]),
//! so the ingredients below are stand-ins chosen by this test, stated as element-count vectors: a diol
//! (1,4-butanediol), a triol (trimethylolpropane) and a diisocyanate (hexamethylene diisocyanate). When BD-018 lands,
//! this test must read the fixture instead; until then the "reads the journey fixture" and "validated against BD-018's
//! schema" items are NOT met. The log lines carry colour null (an enclosure before admission has no colour) and
//! grants [].
//! Green proves: every stand-in ingredient gets an interval molar mass from the pinned pack and the run logs one line
//! per ingredient; an ingredient with an element absent from the pack is logged as a refusal and fails.

mod support;

use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit, molar_mass};
use fchem_elements::table::{AtomicWeightTable, PACK_BLAKE3_HEX};
use fchem_elements::{Element, RefusalCode};
use std::time::Instant;

fn counts(pairs: &[(&str, i128)]) -> ElementCounts {
    pairs
        .iter()
        .map(|(s, n)| (Element::parse(s).unwrap(), *n))
        .collect()
}

fn render_counts(vector: &ElementCounts) -> String {
    let fields: Vec<String> = vector.iter().map(|(e, n)| format!("\"{e}\":{n}")).collect();
    format!("{{{}}}", fields.join(","))
}

#[test]
fn j0_network_stoichiometry_logs_each_ingredient_molar_mass_interval() {
    let table = AtomicWeightTable::pinned().unwrap();
    let ingredients = [
        (
            "diol:1,4-butanediol",
            counts(&[("C", 4), ("H", 10), ("O", 2)]),
        ),
        (
            "triol:trimethylolpropane",
            counts(&[("C", 6), ("H", 14), ("O", 3)]),
        ),
        (
            "diisocyanate:hexamethylene-diisocyanate",
            counts(&[("C", 8), ("H", 12), ("N", 2), ("O", 2)]),
        ),
    ];
    let mut lines = Vec::new();
    for (name, vector) in &ingredients {
        let started = Instant::now();
        let mass = molar_mass(table, vector, MolarMassUnit::GramPerMole).unwrap_or_else(|e| {
            panic!("stage stoichiometry, ingredient {name}: expected an interval, got {e}")
        });
        assert!(mass.exact().lo() < mass.exact().hi());
        lines.push(
            support::LogLine {
                bead: "BD-032.08",
                journey: Some("J-B-01"),
                stage: "stoichiometry",
                inputs: format!(
                    "{{\"ingredient\":{},\"counts\":{},\"pack_blake3\":{}}}",
                    support::json_str(name),
                    render_counts(vector),
                    support::json_str(PACK_BLAKE3_HEX)
                ),
                outcome: format!(
                    "{{\"molar_mass_g_per_mol\":{{\"exact\":{},\"f64\":[{:e},{:e}]}}}}",
                    support::json_str(&mass.exact().to_string()),
                    mass.enclosure().lo(),
                    mass.enclosure().hi()
                ),
                refusal: None,
                started,
            }
            .render(),
        );
    }
    // A planted ingredient over an element with no standard atomic weight: the refusal is logged and is a failure.
    let started = Instant::now();
    let planted = counts(&[("Tc", 1), ("O", 4), ("H", 1)]);
    let refusal = molar_mass(table, &planted, MolarMassUnit::GramPerMole).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::UnknownElement);
    lines.push(
        support::LogLine {
            bead: "BD-032.08",
            journey: Some("J-B-01"),
            stage: "stoichiometry",
            inputs: format!(
                "{{\"ingredient\":\"planted:pertechnetic-acid\",\"counts\":{}}}",
                render_counts(&planted)
            ),
            outcome: "\"refused\"".to_owned(),
            refusal: Some(refusal.code.as_str()),
            started,
        }
        .render(),
    );
    let digest = support::emit("bd-032.08-e2e-j0-network-stoichiometry.jsonl", &lines);
    assert_eq!(digest.len(), 64);
}
