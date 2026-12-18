//! BD-036.14, G-VV-CGX-04: every `MoleculeId` key path uses all 32 bytes; the PD-47
//! short-prefix alias is caught.
//!
//! Green proves: ids differing only in the last byte stay distinct under `==`, `Ord`,
//! `Hash`, display and pack-safe forms; short strings do not parse; seeded pairs with a
//! shared prefix of random length stay distinct on every key path; the PD-47 8-byte key
//! aliases a shared-prefix pair and the gate check reports it; no public function in the
//! crate's source takes or returns a byte array shorter than 32. The no-`From<[u8; 8]>`
//! check is the `compile_fail` doctest in `src/id.rs`. Green does NOT prove anything about
//! key paths in crates that consume `MoleculeId`.

mod support;

use fchem_molgraph::MoleculeId;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Instant;
use support::planted::{aliases, pd47_prefix_key};
use support::{Log, Rng};

fn pair_with_shared_prefix(rng: &mut Rng, shared: usize) -> (MoleculeId, MoleculeId) {
    let mut a = [0u8; 32];
    for byte in &mut a {
        *byte = rng.below(256) as u8;
    }
    let mut b = a;
    // Differ at `shared` (and possibly after).
    b[shared] ^= 1 + rng.below(255) as u8;
    for byte in b.iter_mut().skip(shared + 1) {
        *byte = rng.below(256) as u8;
    }
    (
        MoleculeId::from_full_bytes(a),
        MoleculeId::from_full_bytes(b),
    )
}

/// Every key path keeps `a` and `b` distinct.
fn all_paths_distinct(a: MoleculeId, b: MoleculeId) -> bool {
    let hashed: HashSet<MoleculeId> = [a, b].into_iter().collect();
    let ordered: BTreeSet<MoleculeId> = [a, b].into_iter().collect();
    let mut by_hash: HashMap<MoleculeId, u8> = HashMap::new();
    by_hash.insert(a, 1);
    by_hash.insert(b, 2);
    let mut by_ord: BTreeMap<MoleculeId, u8> = BTreeMap::new();
    by_ord.insert(a, 1);
    by_ord.insert(b, 2);
    a != b
        && a.cmp(&b) != std::cmp::Ordering::Equal
        && hashed.len() == 2
        && ordered.len() == 2
        && by_hash.len() == 2
        && by_ord.len() == 2
        && a.display() != b.display()
        && a.pack_safe() != b.pack_safe()
        && a.display().parse::<MoleculeId>() == Ok(a)
        && b.pack_safe().parse::<MoleculeId>() == Ok(b)
}

#[test]
fn cgx_04_honest_last_byte_difference_stays_distinct() {
    let mut log = Log::new("cgx_04_last_byte.jsonl", "BD-036.14");
    let started = Instant::now();
    let a = MoleculeId::from_full_bytes([7u8; 32]);
    let mut bytes = [7u8; 32];
    bytes[31] = 8;
    let b = MoleculeId::from_full_bytes(bytes);
    let display = a.display();
    let ok = all_paths_distinct(a, b)
        && display[..display.len() - 1].parse::<MoleculeId>().is_err()
        && a.pack_safe()[..30].parse::<MoleculeId>().is_err();
    log.fixture(
        "cgx-04/honest/last-byte",
        &format!("{a} {b}"),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok);
}

#[test]
fn cgx_04_honest_shared_prefix_pairs_stay_distinct_on_every_key_path() {
    let mut log = Log::new("cgx_04_property.jsonl", "BD-036.14");
    let seed = support::master_seed(0xC6_0004);
    let pairs = 5_000;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    for case in 0..pairs {
        let shared = rng.below(32);
        let (a, b) = pair_with_shared_prefix(&mut rng, shared);
        assert!(
            all_paths_distinct(a, b),
            "seed {seed} case {case}: prefix {shared} collapsed {a} and {b}"
        );
    }
    log.property(
        "cgx-04/honest/shared-prefix-pairs",
        seed,
        pairs,
        true,
        started,
    );
    log.emit();
}

#[test]
fn cgx_04_planted_pd47_short_prefix_alias_is_reported() {
    let mut log = Log::new("cgx_04_planted_pd47.jsonl", "BD-036.14");
    let seed = support::master_seed(0xC6_0047);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let mut ids = Vec::new();
    for _ in 0..50 {
        let shared = 8 + rng.below(24);
        let (a, b) = pair_with_shared_prefix(&mut rng, shared);
        ids.push(a);
        ids.push(b);
    }
    let honest = aliases(&ids, |id| *id);
    let planted = aliases(&ids, pd47_prefix_key);
    // The gate check reports the alias on the planted key and none on the full key.
    let gate_fails_on_planted = planted > 0 && honest == 0;
    log.property(
        "cgx-04/planted-pd47",
        seed,
        ids.len(),
        gate_fails_on_planted,
        started,
    );
    log.emit();
    assert!(
        gate_fails_on_planted,
        "seed {seed}: planted aliases {planted}, honest aliases {honest}"
    );
}

#[test]
fn cgx_04_public_api_has_no_sub_32_byte_key() {
    let mut log = Log::new("cgx_04_source.jsonl", "BD-036.14");
    let started = Instant::now();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text
                .lines()
                .filter(|l| l.trim_start().starts_with("pub fn") || l.contains("impl From<"))
            {
                let mut rest = line;
                while let Some(at) = rest.find("[u8; ") {
                    let after = &rest[at + 5..];
                    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
                    if digits.parse::<usize>().is_ok_and(|n| n < 32) {
                        offenders.push(format!("{}: {}", path.display(), line.trim()));
                    }
                    rest = after;
                }
            }
        }
    }
    let ok = offenders.is_empty();
    log.fixture(
        "cgx-04/source-no-short-key",
        "src/**/*.rs pub fn",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{offenders:?}");
}

/// FW-60.02c: G-VV-CGX-04's null run. It uses 1,024 seeded pairs of distinct ids that share a prefix of 8 to 31
/// bytes. Each id in a pair is respelled two ways: display text parsed back, and pack-safe text parsed back. A
/// respelling must equal its id, find the id's entry in a `HashMap` and a `BTreeMap`, and stay distinct from the
/// pair's other id on every key path. A false alarm is any respelling that fails one of these. The planted PD-47 key,
/// the first 8 bytes, must alias the same respellings with the other id.
#[test]
fn fw60_02c_cgx_04_null_variants_over_respelled_ids() {
    const PAIRS: usize = 1_024;
    let seed = support::master_seed(600_225);
    let mut rng = Rng::new(seed);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    for case in 0..PAIRS {
        let shared = 8 + rng.below(24) as usize;
        let (a, b) = pair_with_shared_prefix(&mut rng, shared);
        let by_hash: HashMap<MoleculeId, u8> = [(a, 1), (b, 2)].into_iter().collect();
        let by_ord: BTreeMap<MoleculeId, u8> = [(a, 1), (b, 2)].into_iter().collect();
        for (id, other, slot) in [(a, b, 1u8), (b, a, 2u8)] {
            for spelling in [id.display(), id.pack_safe()] {
                variants += 1;
                let ok = match spelling.parse::<MoleculeId>() {
                    Ok(back) => {
                        back == id
                            && by_hash.get(&back) == Some(&slot)
                            && by_ord.get(&back) == Some(&slot)
                            && all_paths_distinct(back, other)
                    }
                    Err(_) => false,
                };
                if !ok {
                    false_alarms += 1;
                    if first.len() < 5 {
                        first.push(format!("case {case} prefix {shared}: {spelling}"));
                    }
                }
                if let Ok(back) = spelling.parse::<MoleculeId>() {
                    planted += usize::from(pd47_prefix_key(&back) == pd47_prefix_key(&other));
                }
            }
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CGX-04\"],\"pairs\":{PAIRS},\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_pd47_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert_eq!(planted, variants, "PD-47 missed a shared-prefix respelling");
}
