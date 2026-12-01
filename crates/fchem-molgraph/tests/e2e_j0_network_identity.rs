//! BD-036.16: e2e `J0-network/identity` (J-B-01): ingredient molecules parsed, hashed,
//! written, re-read and logged.
//!
//! The ingredient list comes from BD-018's journey fixture
//! `data/journeys/j-b-01-network/ingredients.toml`: its `journey_id` and every `[[ingredient]]`
//! `id`. Those cards carry no structures (BD-065 owns their stage content), so each id's
//! stand-in structure comes from this bead's fixture `tests/data/j_b_01_ingredients.tsv`; a
//! journey ingredient without a structure row fails the test, as does a row for an id the
//! journey does not list (except the planted malformed row, which must refuse). Green proves:
//! each journey ingredient reads, gets a `MoleculeId`, writes, and re-reads to the same id;
//! the planted row is logged with its typed refusal; one §56.0 line per row with journey
//! `J-B-01`, stage `identity` and a StageOutcome, every rule of docs/delivery/LOG_SCHEMA.md
//! asserted except `git_rev`, which needs the runner's `FCHEM_GIT_REV`. Green does NOT prove
//! `cargo xtask check-log` accepts the file (it is written on the rch worker), nor anything
//! about the real ingredients, whose structures are stand-ins.

mod support;

use fchem_molgraph::{AromaticForm, read_smiles, write_smiles};
use std::time::Instant;
use support::{Log, input_digest, json_str};

const INGREDIENTS: &str = include_str!("../../../data/journeys/j-b-01-network/ingredients.toml");
const STRUCTURES: &str = include_str!("data/j_b_01_ingredients.tsv");

/// `journey_id` and the `[[ingredient]]` ids of the journey's ingredients.toml. A line
/// reader for the two keys used, not a TOML parser: it fails on any value it cannot read.
fn journey_ingredients(text: &str) -> (String, Vec<String>) {
    let value = |line: &str| -> String {
        let (_, raw) = line.split_once('=').expect("key = value");
        let raw = raw.trim();
        assert!(
            raw.len() >= 2
                && raw.starts_with('"')
                && raw.ends_with('"')
                && !raw[1..raw.len() - 1].contains('"'),
            "unreadable value in ingredients.toml: {line:?}"
        );
        raw[1..raw.len() - 1].to_owned()
    };
    let mut journey = None;
    let mut ids = Vec::new();
    let mut in_ingredient = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_ingredient = line == "[[ingredient]]";
            continue;
        }
        let key = line.split('=').next().unwrap_or("").trim();
        if !in_ingredient && key == "journey_id" {
            journey = Some(value(line));
        } else if in_ingredient && key == "id" {
            ids.push(value(line));
        }
    }
    (journey.expect("ingredients.toml has no journey_id"), ids)
}

#[test]
fn j0_network_identity_parses_hashes_writes_and_rereads_each_ingredient() {
    let mut log = Log::new("bd036_16_e2e_j0_network_identity.jsonl", "BD-036.16").journey("J-B-01");
    let (journey, ids) = journey_ingredients(INGREDIENTS);
    assert_eq!(
        journey, "J-B-01",
        "ingredients.toml belongs to another journey"
    );
    assert!(
        !ids.is_empty(),
        "the J-B-01 ingredients.toml lists no ingredient"
    );
    let rows: Vec<Vec<&str>> = STRUCTURES
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split('\t').collect())
        .collect();
    for row in &rows {
        assert_eq!(row.len(), 4, "malformed fixture row {row:?}");
        assert!(
            ids.iter().any(|id| id == row[0]) || row[0].starts_with("planted-"),
            "structure row {} names no J-B-01 ingredient",
            row[0]
        );
    }
    for id in &ids {
        assert!(
            rows.iter().any(|row| row[0] == id),
            "J-B-01 ingredient {id} has no structure row in tests/data/j_b_01_ingredients.tsv"
        );
    }
    let mut hashed = 0;
    let mut refused = 0;
    for row in &rows {
        let started = Instant::now();
        let (id, name, smiles, expected) = (row[0], row[1], row[2], row[3]);
        let inputs = vec![
            ("ingredients".to_owned(), input_digest(INGREDIENTS)),
            ("structure".to_owned(), input_digest(&row.join("\t"))),
        ];
        let mut extra = vec![
            ("ingredient".to_owned(), json_str(id)),
            ("name".to_owned(), json_str(name)),
            ("smiles".to_owned(), json_str(smiles)),
        ];
        match read_smiles(smiles) {
            Ok(molecule) => {
                let molecule_id = molecule
                    .id()
                    .unwrap_or_else(|r| panic!("stage identity, {id}: {r}"));
                let written = write_smiles(&molecule, AromaticForm::Perceived)
                    .unwrap_or_else(|e| panic!("stage identity, {id}: write failed: {e}"));
                let reread = read_smiles(&written.text)
                    .unwrap_or_else(|r| {
                        panic!(
                            "stage identity, {id}: re-read of {:?} refused: {r}",
                            written.text
                        )
                    })
                    .id()
                    .unwrap();
                let ok = expected == "id" && reread == molecule_id;
                extra.push(("molecule_id".to_owned(), json_str(&molecule_id.display())));
                extra.push(("written".to_owned(), json_str(&written.text)));
                let outcome = if ok { "Evaluated" } else { "Failed" };
                log.record("identity", inputs, extra, outcome, None, started);
                assert!(
                    ok,
                    "stage identity, {id}: expected {expected}, id {molecule_id}, re-read {reread}"
                );
                hashed += 1;
            }
            Err(refusal) => {
                let code = refusal.code.as_str();
                log.record("identity", inputs, extra, "Refused", Some(code), started);
                assert_eq!(
                    expected, code,
                    "stage identity, {id}: expected {expected}, refused {refusal}"
                );
                refused += 1;
            }
        }
    }
    let digest = log.emit();
    println!("J-B-01 identity: {hashed} hashed, {refused} refused, log blake3 {digest}");
    assert_eq!((hashed, refused), (ids.len(), 1));
}
