//! BD-043.05: G-ID-05 (§30.7, §50.1; INV-ID-09), the run-time unit-test arm.
//!
//! Green proves: over the crate's public key paths (the join `join_on_id`, the cache lookups `RecordStore::contains`,
//! `encoding`, `get` and `lookup_text`, and the store seal), two ids that share their first 8 bytes (the width of
//! fs-matdb's `provenance_prefix`) but differ in any later byte never match, equal ids do, and the seal tells them
//! apart; the same checks catch the planted `provenance_prefix_join`, `PrefixCache` and `prefix_seal` below (CGR-06:
//! the planted arm exists, is not ignored, and is asserted to fail). The ast-grep arm is `lints/g_id_05.yml`, run
//! outside cargo over `src/` (honest, no match) and over this file (planted, matches the defects below).
//! Green does NOT prove BLAKE3 collision resistance, nor anything about crates other than `fchem-registry`.

mod support;

use fchem_elements::codec::{Id, IdKind};
use fchem_registry::{RecordStore, StructureRef, StructureTag, join_on_id};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, b3};

const BEAD: &str = "BD-043.05";

enum Probe {}
impl IdKind for Probe {
    const KIND: &'static str = "probe";
}

type Keyed = [(Id<Probe>, u32)];
type Join = fn(&Keyed, &Keyed) -> Vec<(u32, u32)>;

fn honest_join(left: &Keyed, right: &Keyed) -> Vec<(u32, u32)> {
    join_on_id(left, right)
        .into_iter()
        .map(|(_, l, r)| (*l, *r))
        .collect()
}

/// PLANTED (G-ID-05): a join on an 8-byte `provenance_prefix`. The ast-grep rule and `check_join` must both catch it.
fn provenance_prefix_join(left: &Keyed, right: &Keyed) -> Vec<(u32, u32)> {
    let provenance_prefix =
        |id: &Id<Probe>| -> [u8; 8] { id.as_bytes()[..8].try_into().expect("8 bytes") };
    let mut joined = Vec::new();
    for (l_id, l) in left {
        for (r_id, r) in right {
            if provenance_prefix(l_id) == provenance_prefix(r_id) {
                joined.push((*l, *r));
            }
        }
    }
    joined
}

/// Ids equal to `base` in their first 8 bytes and different at byte `at` (8..32).
fn sharing_prefix(base: [u8; 32], at: usize) -> Id<Probe> {
    let mut bytes = base;
    bytes[at] ^= 0x01;
    Id::from_full_bytes(bytes)
}

fn check_join(join: Join) -> Result<(), String> {
    let base = fs_blake3::hash_bytes(b"g-id-05 base").0;
    let a = Id::<Probe>::from_full_bytes(base);
    if join(&[(a, 1)], &[(a, 2)]) != vec![(1, 2)] {
        return Err("equal full ids did not join".into());
    }
    for at in 8..32 {
        let b = sharing_prefix(base, at);
        if !join(&[(a, 1)], &[(b, 2)]).is_empty() {
            return Err(format!(
                "provenance_prefix join not detected: ids differing at byte {at} joined"
            ));
        }
    }
    Ok(())
}

/// PLANTED (G-ID-05): a cache keyed by the 8-byte prefix.
struct PrefixCache(BTreeMap<[u8; 8], Vec<u8>>);

impl PrefixCache {
    fn lookup(&self, id: &Id<StructureTag>) -> Option<&Vec<u8>> {
        self.0
            .get(&<[u8; 8]>::try_from(&id.as_bytes()[..8]).expect("8 bytes"))
    }
}

fn check_lookup(
    lookup: &dyn Fn(&Id<StructureTag>) -> bool,
    stored: Id<StructureTag>,
) -> Result<(), String> {
    if !lookup(&stored) {
        return Err("the stored full id was not found".into());
    }
    for at in 8..32 {
        let mut bytes = *stored.as_bytes();
        bytes[at] ^= 0x01;
        if lookup(&Id::from_full_bytes(bytes)) {
            return Err(format!(
                "short-key cache hit: an id differing at byte {at} found the record"
            ));
        }
    }
    Ok(())
}

/// PLANTED (G-ID-05): a seal over 8-byte prefixes only.
fn prefix_seal(ids: &[Id<Probe>]) -> [u8; 32] {
    let mut text = Vec::new();
    for id in ids {
        text.extend_from_slice(&id.as_bytes()[..8]);
    }
    fs_blake3::hash_bytes(&text).0
}

#[test]
fn g_id_05_honest_arm_full_width_join_lookup_and_seal() {
    let started = Instant::now();
    check_join(honest_join).unwrap_or_else(|e| panic!("honest join: {e}"));

    let mut store = RecordStore::new();
    let sref = StructureRef::network(&fchem_registry::NetworkModelId::from_full_bytes([0x11; 32]));
    let stored = store.insert(&sref).unwrap();
    check_lookup(&|id| store.contains(id), stored).unwrap_or_else(|e| panic!("contains: {e}"));
    check_lookup(&|id| store.encoding(id).is_some(), stored)
        .unwrap_or_else(|e| panic!("encoding: {e}"));
    check_lookup(
        &|id| store.get::<StructureRef>(id).unwrap().is_some(),
        stored,
    )
    .unwrap_or_else(|e| panic!("get: {e}"));
    check_lookup(
        &|id| {
            store
                .lookup_text::<StructureTag>(&id.display())
                .unwrap()
                .is_some()
        },
        stored,
    )
    .unwrap_or_else(|e| panic!("lookup_text: {e}"));
    assert!(
        store.lookup_text::<StructureTag>(&stored.short()).is_err(),
        "the short form is not a key"
    );

    // The seal separates stores whose records differ, and it covers every stored byte.
    let mut other = RecordStore::new();
    other
        .insert(&StructureRef::network(
            &fchem_registry::NetworkModelId::from_full_bytes([0x12; 32]),
        ))
        .unwrap();
    assert_ne!(store.seal(), other.seal());
    let mut keyed = RecordStore::new();
    keyed
        .record_upstream_key(
            "glass_transition_temperature",
            "glass-transition-temperature",
        )
        .unwrap();
    assert_ne!(keyed.seal(), store.seal());

    let line = LogLine::check(BEAD, "g-id-05/honest", started)
        .input("record", b3(&fchem_elements::codec::encode(&sref)))
        .extra(
            "paths",
            support::json_str("join_on_id, contains, encoding, get, lookup_text, seal"),
        )
        .render();
    support::emit("bd-043-05-g-id-05-honest.jsonl", &[line]);
}

#[test]
fn g_id_05_planted_arm_provenance_prefix_join_cache_and_seal_fail() {
    let started = Instant::now();
    let join_err =
        check_join(provenance_prefix_join).expect_err("provenance_prefix join not detected");
    assert!(
        join_err.contains("provenance_prefix join not detected"),
        "{join_err}"
    );

    let mut store = RecordStore::new();
    let sref = StructureRef::network(&fchem_registry::NetworkModelId::from_full_bytes([0x11; 32]));
    let stored = store.insert(&sref).unwrap();
    let mut cache = PrefixCache(BTreeMap::new());
    cache.0.insert(
        stored.as_bytes()[..8].try_into().unwrap(),
        store.encoding(&stored).unwrap().to_vec(),
    );
    let cache_err = check_lookup(&|id| cache.lookup(id).is_some(), stored)
        .expect_err("short-key cache not detected");
    assert!(cache_err.contains("short-key cache hit"), "{cache_err}");

    let base = fs_blake3::hash_bytes(b"g-id-05 seal").0;
    let a = Id::<Probe>::from_full_bytes(base);
    let b = sharing_prefix(base, 31);
    assert_eq!(
        prefix_seal(&[a]),
        prefix_seal(&[b]),
        "the planted seal cannot tell the two ids apart"
    );

    let line = LogLine::check(BEAD, "g-id-05/planted", started)
        .input("record", b3(&fchem_elements::codec::encode(&sref)))
        .extra(
            "caught",
            format!(
                "[{},{}]",
                support::json_str(&join_err),
                support::json_str(&cache_err)
            ),
        )
        .render();
    support::emit("bd-043-05-g-id-05-planted.jsonl", &[line]);
}

#[test]
fn g_id_05_ast_grep_rule_reads_back() {
    let rule = include_str!("../lints/g_id_05.yml");
    for needle in [
        "id: g-id-05-short-identity-key",
        "$ID.as_bytes()[$RANGE]",
        "^provenance_prefix",
        "array_type",
    ] {
        assert!(rule.contains(needle), "lints/g_id_05.yml lost {needle:?}");
    }
    // The planted targets the rule must match stay in this file.
    let this = include_str!("g_id_05.rs");
    assert!(this.contains("fn provenance_prefix_join(") && this.contains("struct PrefixCache("));
}
