//! BD-551.01: the atomic-weight pack carries its table version, content hash and normal-material applicability
//! predicate (INV-ID-92), every molar-mass claim exposes them, and a pack missing any of the three refuses to load.
//!
//! Green proves: the pinned pack exposes version, BLAKE3 content hash and the predicate (kind `NormalTerrestrial`, the
//! CIAAW definition quoted from the fetched normal-materials page, its source row and locator); a molar-mass claim
//! carries exactly that metadata; removing the version, any predicate key, or the hash pin refuses the whole pack;
//! 1,000 seeded single-byte mutations of the pack text each change the hash and never load under the pin.
//! Green does NOT prove: that the quoted wording matches the live CIAAW page today (it was compared with the page
//! fetched on 2026-12-02 when the pack was edited), that any sample is normal material, or anything about a batch.

mod support;

use fchem_elements::isotope::ordinary_molar_mass_claim;
use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit};
use fchem_elements::table::{Applicability, AtomicWeightTable, PACK_BLAKE3_HEX, PACK_TEXT};
use fchem_elements::{Element, RefusalCode};
use std::time::Instant;
use support::log56::{Line, b3, seed};
use support::{Rng, json_str, master_seed};

const BEAD: &str = "BD-551.01";

fn table() -> &'static AtomicWeightTable {
    AtomicWeightTable::pinned().expect("the pinned pack loads")
}

fn without_line(prefix: &str) -> String {
    let mut removed = 0;
    let text: String = PACK_TEXT
        .lines()
        .filter(|line| {
            let drop = line.starts_with(prefix);
            removed += usize::from(drop);
            !drop
        })
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(removed, 1, "{prefix:?} must match exactly one line");
    text
}

/// Unit: the loaded pack exposes version, hash and predicate; the hash is the canonical content hash (BLAKE3 of the
/// pack text); a molar-mass claim carries the same three fields.
#[test]
fn the_loaded_pack_exposes_version_hash_and_predicate_and_every_claim_carries_them() {
    let started = Instant::now();
    let table = table();
    let meta = table.metadata();
    assert_eq!(meta.table.version, "CIAAW Standard Atomic Weights 2024");
    assert_eq!(meta.table.digest.to_hex(), PACK_BLAKE3_HEX);
    assert_eq!(
        meta.table.digest,
        fs_blake3::hash_bytes(PACK_TEXT.as_bytes()),
        "the hash is BLAKE3 of the pack text"
    );
    assert_eq!(
        meta.table.display(),
        format!("CIAAW Standard Atomic Weights 2024@{PACK_BLAKE3_HEX}")
    );
    let predicate = &meta.predicate;
    assert_eq!(predicate.kind, Applicability::NormalTerrestrial);
    assert_eq!(predicate.kind.as_str(), "NormalTerrestrial");
    // The plan's §13.1 FACT quotes this clause of the same definition.
    for clause in [
        "Normal materials include all substances, except",
        "subjected to substantial deliberate, undisclosed, or inadvertent artificial isotopic modification",
        "(2) extraterrestrial materials",
        "(3) isotopically anomalous specimens",
    ] {
        assert!(
            predicate.text.contains(clause),
            "{clause:?} in {:?}",
            predicate.text
        );
    }
    assert!(
        !predicate.text.contains("  "),
        "whitespace runs are collapsed"
    );
    assert_eq!(predicate.provenance.source_id, "ciaaw-nm-2018");
    assert!(predicate.provenance.locator.contains("Definition"));
    let source = table
        .source("ciaaw-nm-2018")
        .expect("the predicate's source row");
    assert_eq!(source.url, "https://www.ciaaw.org/normal-materials.htm");
    assert_eq!(source.retrieved, "2026-12-02");
    assert_eq!(table.predicate(), predicate);

    let mut counts = ElementCounts::new();
    counts.insert(Element::parse("C").unwrap(), 4);
    counts.insert(Element::parse("H").unwrap(), 10);
    counts.insert(Element::parse("O").unwrap(), 2);
    let claim = ordinary_molar_mass_claim(table, &counts, MolarMassUnit::GramPerMole).unwrap();
    assert_eq!(
        claim.pack, meta,
        "the claim carries version, hash and predicate"
    );
    assert!(!claim.is_isotope_specific());
    let conditions = claim.conditions();
    assert!(conditions.contains(&meta.table.display()), "{conditions}");
    assert!(conditions.contains("NormalTerrestrial"), "{conditions}");

    let line = Line::check(BEAD, "pack/metadata", started)
        .input("pack", b3(PACK_TEXT.as_bytes()))
        .extra("version", json_str(&meta.table.version))
        .extra("digest", json_str(&meta.table.digest.to_hex()))
        .extra("predicate", json_str(predicate.kind.as_str()))
        .extra(
            "predicate_source",
            json_str(&predicate.provenance.source_id),
        )
        .render();
    support::emit("bd551_01_metadata.jsonl", &[line]);
}

/// Unit (planted): a pack missing its version, any of the predicate's four keys, a known predicate kind or source, or
/// its hash pin refuses to load whole; the honest pack loads.
#[test]
fn a_pack_missing_version_hash_or_predicate_refuses_to_load() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let mut planted: Vec<(&str, String, String)> = Vec::new();
    for (case, prefix) in [
        ("no-version", "meta\tedition\t"),
        ("no-predicate", "meta\tpredicate\t"),
        ("no-predicate-text", "meta\tpredicate_text\t"),
        ("no-predicate-source", "meta\tpredicate_source\t"),
        ("no-predicate-locator", "meta\tpredicate_locator\t"),
    ] {
        planted.push((case, without_line(prefix), PACK_BLAKE3_HEX.to_owned()));
    }
    planted.push((
        "unknown-predicate-kind",
        PACK_TEXT.replace(
            "meta\tpredicate\tNormalTerrestrial",
            "meta\tpredicate\tAnyMaterial",
        ),
        PACK_BLAKE3_HEX.to_owned(),
    ));
    planted.push((
        "predicate-source-unlisted",
        PACK_TEXT.replace(
            "meta\tpredicate_source\tciaaw-nm-2018",
            "meta\tpredicate_source\tciaaw-nm-1984",
        ),
        PACK_BLAKE3_HEX.to_owned(),
    ));
    planted.push(("no-hash-pin", PACK_TEXT.to_owned(), String::new()));
    planted.push((
        "malformed-hash-pin",
        PACK_TEXT.to_owned(),
        PACK_BLAKE3_HEX.to_uppercase(),
    ));
    for (case, text, pin) in &planted {
        let structural = case.starts_with("no-hash") || case.starts_with("malformed-hash");
        if !structural {
            assert_ne!(text, PACK_TEXT, "{case}: the plant must change the text");
            let refusal = AtomicWeightTable::parse(text).unwrap_err();
            assert_eq!(refusal.code, RefusalCode::UnknownElement, "{case}");
        }
        let refusal = AtomicWeightTable::parse_with_digest(text, pin).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::UnknownElement, "{case}");
        assert!(
            refusal.reason.contains("atomic-weight pack refused"),
            "{case}: {}",
            refusal.reason
        );
        lines.push(
            Line::check(BEAD, format!("pack/{case}"), started)
                .input("pack", b3(text.as_bytes()))
                .refusal(Some(refusal.code.as_str()))
                .extra("reason", json_str(&refusal.reason))
                .render(),
        );
    }
    // The missing-key refusals name the key.
    let refusal = AtomicWeightTable::parse(&without_line("meta\tpredicate_text\t")).unwrap_err();
    assert!(
        refusal.reason.contains("predicate_text"),
        "{}",
        refusal.reason
    );
    let refusal = AtomicWeightTable::parse_with_digest(PACK_TEXT, "").unwrap_err();
    assert!(
        refusal.reason.contains("no pinned content hash"),
        "{}",
        refusal.reason
    );
    // Honest control.
    assert!(AtomicWeightTable::parse_with_digest(PACK_TEXT, PACK_BLAKE3_HEX).is_ok());
    lines.push(
        Line::check(BEAD, "pack/honest", started)
            .input("pack", b3(PACK_TEXT.as_bytes()))
            .render(),
    );
    support::emit("bd551_01_refusals.jsonl", &lines);
}

/// Property: over 1,000 seeded single-byte mutations of the pack text (random offset, random replacement byte
/// different from the original), every mutation changes the content hash and none loads under the pinned digest.
/// A failing case prints its seed, the offset and both bytes. Replay with `FCHEM_TEST_SEED`.
#[test]
fn every_single_byte_mutation_changes_the_hash_and_never_loads_under_the_pin() {
    let started = Instant::now();
    let master = master_seed(0x0551_0001);
    let mut rng = Rng::new(master);
    let original = PACK_TEXT.as_bytes();
    let pinned = fs_blake3::hash_bytes(original);
    const CASES: u64 = 1_000;
    let mut non_utf8 = 0u64;
    for case in 0..CASES {
        let offset = rng.below(original.len() as u64) as usize;
        let from = original[offset];
        let to = (from as u64 + 1 + rng.below(255)) as u8; // any byte but `from`
        assert_ne!(from, to);
        let mut mutated = original.to_vec();
        mutated[offset] = to;
        let fail = |what: &str| {
            format!(
                "seed {master} case {case}: offset {offset}, byte {from:#04x} -> {to:#04x}: {what}"
            )
        };
        assert_ne!(
            fs_blake3::hash_bytes(&mutated),
            pinned,
            "{}",
            fail("the hash did not change")
        );
        match std::str::from_utf8(&mutated) {
            Ok(text) => assert!(
                AtomicWeightTable::parse_with_digest(text, PACK_BLAKE3_HEX).is_err(),
                "{}",
                fail("the mutated pack loaded under the pin")
            ),
            Err(_) => non_utf8 += 1, // not text at all: no loader can read it
        }
    }
    let line = Line::check(BEAD, "pack/byte-mutation-property", started)
        .input("pack", b3(original))
        .input("seed", seed(master))
        .extra("cases", CASES.to_string())
        .extra("non_utf8_cases", non_utf8.to_string())
        .render();
    support::emit("bd551_01_mutation.jsonl", &[line]);
}
