//! BD-052.11: J0-touch (J-A-01) stage `identity`: every stage-2 card resolves to a sealed pack entry with its licence
//! tier and uncertainty status; a card outside the seal does not resolve.
//!
//! Drives the bead-owned fixture `data/journeys/j-a-01-touch/fixtures/seal.toml`: each card is emitted as a measured
//! stand-in pack, placed in a scratch `data/chemdb`, sealed with `fchem-pack seal --write`, and resolved under the
//! checked SEAL. The outside-seal card is logged `Absent` with `refusal` null: §29.6 has no code for it (catalogue
//! gap, reported), and LOG_SCHEMA requires a canonical code on a `Refused` line.
//!
//! Green does NOT prove: anything about the real cards' values (stand-ins), that the real FSRI pack is sealed (no
//! chemdb pack exists at M0), or the journey's later stages (BD-067).

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::{emit, place};
use fchem_packs::licence::parse_tier;
use fchem_packs::seal::{Partition, SealedCorpus};
use fs_matdb::UncertaintyModel;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::Instant;
use support::{
    Line, Scalar, b3, b3_of, emit as emit_log, json_str, material, measured, request, scratch,
    workspace,
};

type Table = BTreeMap<String, String>;

/// The fixture subset: `[[name]]` tables of `key = "string"` (or bare `true`/`false`) lines; comments ignored.
fn tables(text: &str, name: &str) -> Vec<Table> {
    let mut out: Vec<Table> = Vec::new();
    let mut current: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            current = Some(header.to_owned());
            if header == name {
                out.push(Table::new());
            }
            continue;
        }
        let (key, value) = line
            .split_once(" = ")
            .unwrap_or_else(|| panic!("fixture line {line:?}"));
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        if current.as_deref() == Some(name) {
            let table = out.last_mut().expect("inside a table");
            assert!(
                table.insert(key.to_owned(), value.to_owned()).is_none(),
                "duplicate key {key}"
            );
        }
    }
    out
}

/// Build, place and seal the fixture's cards under `ws`; returns the SEAL bytes.
fn build(ws: &Path, cards: &[Table]) -> Vec<u8> {
    let chemdb = ws.join("data/chemdb");
    for card in cards {
        let mut scalar = Scalar::new(&card["property"], &card["value"], &card["unit"]);
        if card["half_width"] != "-" {
            scalar = scalar.stated(&card["half_width"], &card["unit"]);
        }
        let id = &card["pack_id"];
        let m = material(
            id,
            &format!("J-A-01 stand-in for {}", card["ingredient"]),
            "CC-BY-4.0",
            &[scalar],
        );
        let tier = parse_tier(&card["licence_tier"]).expect("fixture tier");
        place(
            &emit(&request(id, m, measured(12), tier)).expect("emit card"),
            &chemdb,
        )
        .expect("place card");
    }
    let out = Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
        .args(["seal", "--write", "--root", ws.to_str().expect("utf-8")])
        .output()
        .expect("run fchem-pack");
    assert!(
        out.status.success(),
        "fchem-pack seal --write: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read(chemdb.join("SEAL")).expect("SEAL")
}

#[test]
fn every_stage_2_card_resolves_under_the_seal() {
    let started = Instant::now();
    let journey = workspace().join("data/journeys/j-a-01-touch");
    let fixture =
        std::fs::read_to_string(journey.join("fixtures/seal.toml")).expect("bead-owned fixture");
    let ingredients =
        std::fs::read_to_string(journey.join("ingredients.toml")).expect("ingredients.toml");
    let cards = tables(&fixture, "card");
    let planted = tables(&fixture, "planted");
    assert_eq!(cards.len(), 4, "§38.8 stage 2 reads four cards");
    assert_eq!(planted.len(), 1);

    // Cards listed in ingredients.toml agree with it on tier and uncertainty status, and every listed one is here.
    let listed = tables(&ingredients, "ingredient");
    for ing in &listed {
        let card = cards
            .iter()
            .find(|c| c["ingredient"] == ing["id"])
            .unwrap_or_else(|| panic!("no card for {}", ing["id"]));
        assert_eq!(card["listed"], "ingredients.toml");
        assert_eq!(card["licence_tier"], ing["licence_tier"], "{}", ing["id"]);
        assert_eq!(
            card["uncertainty_status"], ing["uncertainty_status"],
            "{}",
            ing["id"]
        );
    }

    let ws = scratch("e2e-touch");
    let seal = build(&ws, &cards);
    // Reproducible: a second build from the same fixture gives the same SEAL bytes.
    assert_eq!(
        build(&scratch("e2e-touch-rerun"), &cards),
        seal,
        "rerun SEAL differs"
    );

    let chemdb = ws.join("data/chemdb");
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).expect("sealed corpus scans");
    corpus
        .check_seal_file()
        .expect("SEAL agrees with the corpus");
    let seal_input = b3_of(&corpus.digest);
    let mut lines = Vec::new();
    for card in &cards {
        let sealed = corpus.resolve(&card["pack_id"]).unwrap_or_else(|e| {
            panic!(
                "card {} pack {} missing from seal {seal_input}: {e}",
                card["ingredient"], card["pack_id"]
            )
        });
        assert_eq!(
            sealed.rights.tier.to_string(),
            card["licence_tier"],
            "{}",
            card["ingredient"]
        );
        let compiled = std::fs::read(sealed.dir.join("pack.bin")).expect("compiled");
        let pack = fs_matdb::NormalizedPack::from_bytes(&compiled).expect("decodes");
        let unstated = pack
            .claims()
            .claims_ordered()
            .all(|(_, c)| matches!(c.uncertainty, UncertaintyModel::Unstated));
        let status = if unstated { "unstated" } else { "stated" };
        assert_eq!(status, card["uncertainty_status"], "{}", card["ingredient"]);
        lines.push(
            Line::journey("BD-052.11", "J-A-01", "identity", "Evaluated", started)
                .input("corpus_seal", seal_input.clone())
                .input("seal_file", b3(&seal))
                .input("fixture", b3(fixture.as_bytes()))
                .input("pack", b3(&compiled))
                .extra("card", json_str(&card["ingredient"]))
                .extra("pack_id", json_str(&card["pack_id"]))
                .extra("licence_tier", json_str(&card["licence_tier"]))
                .extra("uncertainty_status", json_str(status))
                .render(),
        );
    }
    for card in &planted {
        let refusal = corpus
            .resolve(&card["pack_id"])
            .expect_err("a card outside the seal must not resolve");
        assert_eq!(refusal.rule, Rule::OutsideSeal);
        lines.push(
            Line::journey("BD-052.11", "J-A-01", "identity", "Absent", started)
                .input("corpus_seal", seal_input.clone())
                .input("fixture", b3(fixture.as_bytes()))
                .extra("card", json_str(&card["ingredient"]))
                .extra("pack_id", json_str(&card["pack_id"]))
                .extra("uncatalogued_rule", json_str(refusal.rule.name()))
                .render(),
        );
    }
    emit_log("bd052_11_e2e.jsonl", &lines);
}
