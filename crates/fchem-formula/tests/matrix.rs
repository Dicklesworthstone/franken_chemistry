//! BD-034.03: `ElementalMatrix` columns, `ChargeVector` and `SpeciesId` labels in canonical order.
//!
//! Green proves: two spellings of one composition give one species with bitwise-identical columns, labels and
//! encoding; hydrate parts sum into one column; elements come in atomic-number order and species in id order; the
//! fs-qty views carry the same values under their own sorted axes; labels exist only for parser-valid formulas (decode
//! refuses anything else); isotope-labelled formulas refuse rather than lose their labels.
//! Green does NOT prove: that a label identifies a molecule (isomers share it), or order independence over random
//! permutations (tests/cg3_01.rs).

mod support;

use fchem_elements::codec::{decode, encode};
use fchem_elements::{Element, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::matrix::CompositionMatrix;
use fs_qty::chemistry::ElementId;
use std::time::Instant;

fn f(text: &str) -> Formula {
    Formula::parse(text).unwrap()
}

fn log(case: &str, input: &str, outcome: &str, refusal: Option<&str>, started: Instant) -> String {
    let stage = format!("formula/matrix/{case}");
    support::LogLine {
        bead: "BD-034.03",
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
fn spellings_of_one_composition_are_one_bitwise_identical_column() {
    let started = Instant::now();
    let water = CompositionMatrix::build(&[f("H2O")]).unwrap();
    let reordered = CompositionMatrix::build(&[f("OH2")]).unwrap();
    assert_eq!(water, reordered);
    assert_eq!(encode(&water), encode(&reordered));
    assert_eq!(
        water.species_ids().unwrap(),
        reordered.species_ids().unwrap()
    );
    assert_eq!(
        water.elemental_matrix().unwrap(),
        reordered.elemental_matrix().unwrap()
    );
    assert_eq!(
        water.elements(),
        [Element::parse("H").unwrap(), Element::parse("O").unwrap()]
    );
    assert_eq!(water.column(0).unwrap(), [2, 1]);
    // Duplicates merge: H2O, OH2 and H2O again are one species.
    let merged = CompositionMatrix::build(&[f("H2O"), f("OH2"), f("H2O")]).unwrap();
    assert_eq!(merged, water);
    let line = log("h2o-oh2", "H2O|OH2", "identical", None, started);
    support::emit("bd-034.03-matrix-spellings.jsonl", &[line]);
}

#[test]
fn hydrate_parts_sum_into_one_column() {
    let hydrate = CompositionMatrix::build(&[f("CuSO4·5H2O")]).unwrap();
    let flat = CompositionMatrix::build(&[f("CuS(O9)H10")]).unwrap();
    assert_eq!(hydrate, flat);
    // Elements by atomic number: H, O, S, Cu.
    let symbols: Vec<&str> = hydrate.elements().iter().map(|e| e.symbol()).collect();
    assert_eq!(symbols, ["H", "O", "S", "Cu"]);
    assert_eq!(hydrate.column(0).unwrap(), [10, 9, 1, 1]);
}

#[test]
fn axes_are_canonical_and_the_fs_qty_views_agree_value_for_value() {
    let set = [f("NaCl"), f("H2O"), f("SO4-2"), f("Na+")];
    let matrix = CompositionMatrix::build(&set).unwrap();
    let symbols: Vec<&str> = matrix.elements().iter().map(|e| e.symbol()).collect();
    assert_eq!(symbols, ["H", "O", "Na", "S", "Cl"]);
    let ids: Vec<_> = matrix.species().iter().map(|(id, _)| *id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted, "species are in id order");
    let elemental = matrix.elemental_matrix().unwrap();
    let charges = matrix.charge_vector().unwrap();
    for (index, (id, formula)) in matrix.species().iter().enumerate() {
        assert_eq!(matrix.index_of(id), Some(index));
        let label = formula.species_id().unwrap();
        assert_eq!(label.as_str(), id.pack_safe());
        assert_eq!(charges.charge(&label), Some(formula.charge()));
        for (row, element) in matrix.elements().iter().enumerate() {
            let element_id = ElementId::new(element.symbol()).unwrap();
            assert_eq!(
                elemental.count(&element_id, &label),
                Some(matrix.column(index).unwrap()[row]),
                "{formula} {element}"
            );
        }
    }
    assert_eq!(matrix.charges().iter().sum::<i128>(), -1);
}

#[test]
fn ids_and_labels_have_their_documented_forms() {
    let id = f("H2O").id();
    let display = id.display();
    let hex = display.strip_prefix("fchem:formula:").unwrap();
    assert!(
        hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    assert_eq!(
        f("H2O").species_id().unwrap().as_str(),
        format!("fchem.formula.{hex}")
    );
    assert_ne!(
        f("H2O").id(),
        f("H2O+").id(),
        "charge is part of the identity"
    );
    assert_ne!(
        f("H2O").id(),
        f("[2]H2O").id(),
        "an isotope label is part of the identity"
    );
}

#[test]
fn labels_exist_only_for_parser_valid_formulas() {
    let started = Instant::now();
    let water = f("H2O");
    let bytes = encode(&water);
    assert_eq!(decode::<Formula>(&bytes).unwrap(), water);
    // Plant: the same encoding with the O count rewritten to 0 (the last i128 count field before the charge).
    // Layout: tag frame, map frame [count, (key frame, value frame)*], charge frame. Rewrite O's value to 0.
    let o_value = 16u64.to_le_bytes();
    let mut planted = bytes.clone();
    let charge_frame = 8 + 16;
    let o_count_end = planted.len() - charge_frame;
    let o_count = o_count_end - 16;
    assert_eq!(
        &planted[o_count - 8..o_count],
        &o_value,
        "layout as documented"
    );
    planted[o_count..o_count_end].copy_from_slice(&0i128.to_le_bytes());
    let refusal = decode::<Formula>(&planted).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    let line = log(
        "decode-zero-count",
        "H2O with O count 0",
        "refused",
        Some(refusal.code.as_str()),
        started,
    );
    support::emit("bd-034.03-matrix-decode.jsonl", &[line]);

    let matrix = CompositionMatrix::build(&[f("H2O"), f("CO2")]).unwrap();
    let matrix_bytes = encode(&matrix);
    assert_eq!(decode::<CompositionMatrix>(&matrix_bytes).unwrap(), matrix);
    let mut tampered = matrix_bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1; // the last charge byte
    assert!(decode::<CompositionMatrix>(&tampered).is_err());
}

#[test]
fn isotope_labelled_species_refuse_rather_than_lose_the_label() {
    let refusal = CompositionMatrix::build(&[f("H2O"), f("[2]H2O")]).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(refusal.reason.contains("[2]H"), "{}", refusal.reason);
    assert_eq!(
        CompositionMatrix::build(&[]).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );
}
