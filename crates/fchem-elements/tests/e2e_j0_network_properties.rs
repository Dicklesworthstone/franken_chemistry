//! BD-604.07: the `J0-network` (J-B-01) stoichiometry stage's §56.0 events carry each `fchem-elements` operation's
//! five-property row (G-VV-103; §45.5; §56.0 rule 2(c)).
//!
//! The rows are read from this crate's `CONTRACT.md` `## Determinism class` table through the typed reader
//! (`OperationProperties::from_cells`, BD-604.01), so a row missing a property fails here naming the operation and the
//! property. One journey line per stand-in ingredient (BD-032.08's three element-count vectors: J-B-01's cards carry
//! OH and NCO numbers, not formulas, BD-065) carries the molar-mass enclosure and the `molar_mass` row's properties; one
//! more carries every row as a nested object keyed by the row's Operation cell. Each line also records the scope that
//! holds on the single-ISA branch (OPEN-SUB-102). `colour` is null (an enclosure before admission has no colour).
//!
//! What green does NOT prove: that any row is true of its code (BD-604.04 soundness, BD-604.05 replay, CG5-02/03), or
//! that the stoichiometry stage's own outputs (NCO:OH index, equivalents balance) exist: they are fchem-formulation's
//! (BD-065). No journey transcript is re-recorded.

mod support;

use fchem_elements::Element;
use fchem_elements::codec::properties::OperationProperties;
use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit, molar_mass};
use fchem_elements::table::{AtomicWeightTable, PACK_BLAKE3_HEX};
use std::time::Instant;
use support::log56::{Line, b3};

const BEAD: &str = "BD-604.07";
const JOURNEY: &str = "J-B-01";

fn rows(contract: &str) -> Vec<(String, OperationProperties)> {
    let section = contract
        .split("\n## Determinism class\n")
        .nth(1)
        .expect("a `## Determinism class` section");
    let section = section.split("\n## ").next().unwrap();
    let mut out = Vec::new();
    let mut in_table = false;
    for line in section.lines() {
        if line.starts_with("| Operation |") {
            in_table = true;
            continue;
        }
        if !line.starts_with('|') {
            in_table = false;
            continue;
        }
        if !in_table || line.starts_with("|---") {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split(" | ").map(str::trim).collect();
        assert_eq!(cells.len(), 6, "a row with five property cells: {line}");
        let p = OperationProperties::from_cells(cells[1], cells[2], cells[3], cells[4], cells[5])
            .unwrap_or_else(|e| {
                panic!(
                    "operation {}: property missing or unreadable: {e}",
                    cells[0]
                )
            });
        out.push((cells[0].to_owned(), p));
    }
    out
}

fn with_branch(p: &OperationProperties) -> String {
    format!(
        "{{\"declared\":{},\"single_isa_branch_replay_scope\":{}}}",
        p.to_json(),
        support::json_str(p.replay().on_single_isa_branch().token())
    )
}

fn counts(pairs: &[(&str, i128)]) -> ElementCounts {
    pairs
        .iter()
        .map(|(s, n)| (Element::parse(s).unwrap(), *n))
        .collect()
}

#[test]
fn j0_network_stoichiometry_events_carry_each_operation_five_property_row() {
    let contract =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CONTRACT.md")).unwrap();
    let ingredients_toml = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/journeys/j-b-01-network/ingredients.toml"
    ))
    .expect("the J-B-01 ingredient list");
    let rows = rows(&contract);
    assert!(
        rows.len() >= 9,
        "every operation row is read: {}",
        rows.len()
    );
    let molar_row = rows
        .iter()
        .find(|(op, _)| op.contains("`molar_mass`"))
        .map(|(_, p)| p)
        .expect("the molar_mass row");
    let table = AtomicWeightTable::pinned().unwrap();
    let stand_ins = [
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
    for (name, c) in &stand_ins {
        let t = Instant::now();
        let m = molar_mass(table, c, MolarMassUnit::GramPerMole).unwrap();
        lines.push(
            Line::check(BEAD, "stoichiometry", t)
                .journey(JOURNEY)
                .input("pack", format!("b3:{PACK_BLAKE3_HEX}"))
                .input("contract", b3(contract.as_bytes()))
                .input("ingredients", b3(ingredients_toml.as_bytes()))
                .outcome("Evaluated")
                .extra("ingredient", support::json_str(name))
                .extra(
                    "molar_mass_g_per_mol",
                    format!(
                        "{{\"exact\":{},\"enclosure_bits\":[\"{:016x}\",\"{:016x}\"]}}",
                        support::json_str(&m.exact().to_string()),
                        m.enclosure().lo().to_bits(),
                        m.enclosure().hi().to_bits()
                    ),
                )
                .extra(
                    "properties",
                    format!("{{\"molar_mass\":{}}}", with_branch(molar_row)),
                )
                .render(),
        );
    }
    let t = Instant::now();
    let nested: Vec<String> = rows
        .iter()
        .map(|(op, p)| format!("{}:{}", support::json_str(op), with_branch(p)))
        .collect();
    lines.push(
        Line::check(BEAD, "stoichiometry", t)
            .journey(JOURNEY)
            .input("contract", b3(contract.as_bytes()))
            .outcome("Evaluated")
            .extra("properties", format!("{{{}}}", nested.join(",")))
            .render(),
    );
    // Every line carries the five properties of every operation it names.
    for line in &lines {
        for key in [
            "\"semantics\":",
            "\"provenance\":",
            "\"replay_scope\":",
            "\"stochastic_estimand\":",
            "\"portability\":",
        ] {
            assert!(line.contains(key), "missing {key} in {line}");
        }
    }
    support::emit("bd-604.07-j-b-01-properties.jsonl", &lines);
}

/// Planted: a row with a property cell blanked fails, naming the operation and the property.
#[test]
fn a_row_missing_a_property_fails_naming_the_operation() {
    let contract =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CONTRACT.md")).unwrap();
    let planted = contract.replacen(
        "| `outward`, `f64_at_or_below`, `f64_at_or_above` | CertifiedEnclosure | VerifiedInterval |",
        "| `outward`, `f64_at_or_below`, `f64_at_or_above` | CertifiedEnclosure |  |",
        1,
    );
    assert_ne!(planted, contract, "the plant applies");
    let err =
        std::panic::catch_unwind(|| rows(&planted)).expect_err("a blank provenance is refused");
    let text = err.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(
        text.contains("`outward`") && text.contains("provenance"),
        "{text}"
    );
}
