//! BD-041.11: J0-network (J-B-01) stage `stoichiometry`. Drives the public API on the §31.5 coating recipe, checks it
//! against the journey's K-VER fixture (`data/journeys/j-b-01-network/fixtures/kver_stoichiometry.toml`), the stage
//! declaration in `journey.toml` and the ingredient cards in `ingredients.toml`, computes the exact equivalent balance
//! and the index r, and logs one §56.0 journey line with the receipts' digest.
//!
//! The recipe is the bead-owned fixture `tests/data/recipes/illustrative-2k-pu-a.toml` (fchem.recipe.v1). The
//! journey's own `recipe.toml` is a BD-065 scaffold in another schema; BD-065 reruns this stage when the journey lands.
//! What green does NOT prove: the network rung (M1), any admission (`colour` is null; BD-050 admits), or that the
//! illustrative values describe a real coating.

mod support;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::equivalents::achieved_index;
use fchem_formulation::recipe::toml::{self, Value};
use fchem_formulation::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;
use support::{Input, Log, decimal, digest, fixture, input_of, json_str, q};

fn journey_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/journeys/j-b-01-network")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn text(value: &Value) -> &str {
    match value {
        Value::Str(s) => s,
        other => panic!("expected a string, found {other:?}"),
    }
}

fn table(value: &Value) -> &BTreeMap<String, Value> {
    match value {
        Value::Table(t) => t,
        other => panic!("expected a table, found {other:?}"),
    }
}

fn range(value: &Value) -> I {
    match value {
        Value::Array(items) => I::new(q(text(&items[0])), q(text(&items[1]))).unwrap(),
        other => panic!("expected a range, found {other:?}"),
    }
}

#[test]
fn j0_network_stoichiometry_index() {
    let started = Instant::now();
    let recipe_text = fixture("recipes/illustrative-2k-pu-a.toml");
    let kver_text = journey_file("fixtures/kver_stoichiometry.toml");
    let journey_text = journey_file("journey.toml");
    let ingredients_text = journey_file("ingredients.toml");
    let mut log = Log::new("e2e_j0_network_index.jsonl", "BD-041.11").journey("J-B-01");
    let inputs = vec![
        ("recipe".to_owned(), input_of(&recipe_text)),
        ("kver".to_owned(), input_of(&kver_text)),
        ("journey".to_owned(), input_of(&journey_text)),
        ("ingredients".to_owned(), input_of(&ingredients_text)),
    ];

    // The stage declaration: owned by this crate, producing the index and the exact balance.
    let stage_block = journey_text
        .split("[[stages]]")
        .find(|b| b.contains("name = \"stoichiometry\""))
        .unwrap();
    assert!(stage_block.contains("owner_crate = \"fchem-formulation\""));
    assert!(
        stage_block.contains("\"nco_oh_index\"")
            && stage_block.contains("\"exact_equivalents_balance\"")
    );

    let compiled = match RecipeDecl::from_toml(&recipe_text).and_then(|d| d.compile()) {
        Ok(compiled) => compiled,
        Err(refused) => {
            log.record(
                "stoichiometry",
                inputs,
                vec![],
                "Refused",
                Some(refused.code.as_str()),
                started,
            );
            log.emit();
            panic!("fixture refusal: {refused}");
        }
    };

    // The recipe agrees with the K-VER fixture slot by slot.
    let kver = toml::parse(&kver_text).unwrap();
    assert_eq!(text(&kver["journey_id"]), "J-B-01");
    assert_eq!(text(&kver["conversions"]), "PU-CONV-1");
    let target = compiled.target_index.unwrap();
    assert_eq!(q(text(&kver["target_index"])), target.value.value());
    assert_eq!(kver["count_water"], Value::Bool(true));
    assert_eq!(target.count_water, Some(true));
    assert_eq!(compiled.spec.amounts()["water"], q(text(&kver["water_g"])));
    let slot_of = |kver_id: &str| match kver_id {
        "illustrative-ester-diol" => "polyester_diol",
        "illustrative-triol" => "triol",
        "illustrative-hdi-trimer" => "hdi_trimer",
        other => panic!("unknown K-VER ingredient {other}"),
    };
    for (kver_id, row) in table(&kver["polyol"]) {
        let row = table(row);
        let slot = slot_of(kver_id);
        assert_eq!(
            compiled.spec.amounts()[slot],
            q(text(&row["mass_g"])),
            "{kver_id}"
        );
        let oh = compiled.cards[slot].oh_number().unwrap().input();
        assert_eq!(oh.bounds(), range(&row["oh_number_range"]), "{kver_id}");
        assert_eq!(
            oh.nominal(),
            Some(q(text(&row["oh_number_nominal"]))),
            "{kver_id}"
        );
    }
    for (kver_id, row) in table(&kver["isocyanate"]) {
        let row = table(row);
        let nco = compiled.cards[slot_of(kver_id)]
            .nco_content()
            .unwrap()
            .input();
        assert_eq!(nco.bounds(), range(&row["nco_pct_range"]));
        assert_eq!(nco.nominal(), Some(q(text(&row["nco_pct_nominal"]))));
    }
    // Ingredient cards: every journey ingredient's licence tier matches the recipe's grade.
    for block in ingredients_text.split("[[ingredient]]").skip(1) {
        let id = block
            .split("id = \"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let tier = block
            .split("licence_tier = \"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert_eq!(
            compiled.cards[slot_of(id)].tier().display_name(),
            tier,
            "{id}"
        );
    }

    // The exact equivalent balance and the index r of the commanded dose.
    let balance = compiled.balance_nominal.as_ref().unwrap();
    let active_h = balance.total_active_h_equivalents;
    assert_eq!(
        active_h,
        I::point(
            R::new(2228, 11221)
                .unwrap()
                .checked_add(R::new(8, 1201).unwrap())
                .unwrap()
        )
    );
    let dose = compiled.spec.amounts()["hdi_trimer"];
    let r = compiled.achieved_index_nominal.as_ref().unwrap().value;
    assert_eq!(
        r,
        I::point(q("105")),
        "r = 105 exactly at the labelled nominals"
    );
    assert_eq!(decimal(dose, 2), text(&kver["dose_counting_water_g"]));
    let nco = NcoContent::new(
        compiled.cards["hdi_trimer"]
            .nco_content()
            .unwrap()
            .input()
            .at_nominal()
            .unwrap(),
    )
    .unwrap();
    let ignoring = q(text(&kver["dose_ignoring_water_g"]));
    let true_index = achieved_index(ignoring, &nco, active_h).unwrap().value;
    assert_eq!(
        decimal(true_index.lo(), 1),
        "101.6",
        "the water-ignoring dose's true index"
    );
    let r_range = compiled.achieved_index_range.as_ref().unwrap().value;
    assert!(r_range.contains(q("105")));

    let receipts: String = compiled
        .spec
        .receipts()
        .iter()
        .map(|r| {
            format!(
                "{}|{}|{}\n",
                r.operation, r.output, r.convention.content_blake3
            )
        })
        .collect();
    let receipts_digest = digest(receipts.as_bytes());
    let mut inputs = inputs;
    inputs.push((
        "receipts".to_owned(),
        Input::Digest(receipts_digest.clone()),
    ));
    log.record(
        "stoichiometry",
        inputs,
        vec![
            (
                "formulation_id".to_owned(),
                json_str(&compiled.spec.id().display()),
            ),
            ("nco_oh_index".to_owned(), json_str(&r.lo().to_string())),
            (
                "nco_oh_index_range".to_owned(),
                json_str(&r_range.to_string()),
            ),
            (
                "active_h_eq".to_owned(),
                json_str(&active_h.lo().to_string()),
            ),
            ("isocyanate_dose_g".to_owned(), json_str(&dose.to_string())),
            (
                "receipts".to_owned(),
                compiled.spec.receipts().len().to_string(),
            ),
        ],
        "Evaluated",
        None,
        started,
    );
    println!("receipts digest {receipts_digest}");
    log.emit();
}
