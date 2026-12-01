//! BD-043.06: G-WEDGE-00 row 3 (§37.5): an fs-matdb pack round trip replays bit-identically.
//!
//! Each case draws a record set of 2-4 `MaterialState`s (random 32-byte chemistry and route ids, a phase from the
//! committed closed vocabulary, revision 0), encodes the set canonically, and writes one fs-matdb material-card pack
//! (FSMCDPK, fs-matdb's own codec at the pinned rev) per state, binding the state's `MaterialStateId` and carrying the
//! record set's digest as the nested claims pack's `source_artifact`. The replay decodes each pack with
//! `from_bytes_verified`, re-encodes it, and reads the state back through `MaterialState::from_fs_matdb`.
//!
//! Green proves: over at least 100 packs, every re-encoding is byte-identical, every pack id verifies, every state and
//! record id read back equals the one written, and the record set re-encodes byte-identically; the planted arm (the
//! record set re-encoded with its map entries reordered) is caught by the byte comparison at the set and at the pack.
//! Green does NOT prove anything about the carrier claim: it is a fixture (`registry_round_trip_fixture`, value 1,
//! uncertainty unstated) that fs-matdb requires in every compiled pack, not a property of any material. It does not use
//! FrankenSim's pinned xtask (BD-181; OPEN-DATA-10), and it emits no `gate_evidence` record (that needs BD-059).

mod support;

use fchem_elements::codec::{Decoder, Encoder, Id};
use fchem_molgraph::MoleculeId;
use fchem_registry::{
    Chemistry, FormulationId, MaterialState, MaterialStateKind, PhaseTag, PhaseVocabulary,
    ProcessRouteId,
};
use fs_blake3::{ContentHash, hash_bytes};
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InterpolationPolicy, NormalizedMaterialCardPack, NormalizedPack, ObservationDataset,
    PropertyClaim, PropertyKey, PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::Dims;
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-043.06";
const CASES: u64 = 100;

type RecordSet = BTreeMap<Id<MaterialStateKind>, MaterialState>;

fn encode_set(set: &RecordSet) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.canonical_map(set);
    encoder.finish()
}

fn decode_set(bytes: &[u8]) -> fchem_elements::Result<RecordSet> {
    let mut decoder = Decoder::new(bytes);
    let set = decoder.canonical_map()?;
    decoder.finish()?;
    Ok(set)
}

/// PLANTED (G-WEDGE-00 row 3): the same frames with the map entries written in reverse key order.
fn planted_reordered_encode(set: &RecordSet) -> Vec<u8> {
    let mut inner = Encoder::new();
    inner.raw(&(set.len() as u64).to_le_bytes());
    for (id, state) in set.iter().rev() {
        inner.field(id);
        inner.canonical(state);
    }
    let payload = inner.finish();
    let mut outer = Encoder::new();
    outer.raw(&(payload.len() as u64).to_le_bytes());
    outer.raw(&payload);
    outer.finish()
}

fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or((a.len() != b.len()).then(|| a.len().min(b.len())))
}

/// The one-claim carrier pack fs-matdb requires (a compiled pack holds at least one observation and one claim).
fn carrier_pack(record_set: ContentHash) -> NormalizedPack {
    let provenance = Provenance {
        source: "fchem-registry BD-043.06 round-trip carrier fixture".to_owned(),
        license: "CC0-1.0 test fixture; not a measurement".to_owned(),
        artifact: Some(record_set),
    };
    let mut claims = ClaimSet::new();
    let observation = claims
        .register_observation(ObservationDataset {
            specimen: "none: identity transport fixture, no specimen".to_owned(),
            method: "none: registry record-set digest carried as the artefact".to_owned(),
            artifact: record_set,
            caveats: "fixture; not a measurement and not a property of any material".to_owned(),
            provenance: provenance.clone(),
        })
        .expect("fixture observation registers");
    claims
        .insert_claim(PropertyClaim {
            key: PropertyKey::new("registry_round_trip_fixture", Dims::NONE),
            value: PropertyValue::Scalar {
                value: 1.0,
                dims: Dims::NONE,
            },
            validity: ValidityDomain::unconstrained(),
            uncertainty: UncertaintyModel::Unstated,
            interpolation: InterpolationPolicy::ConstantWithinValidity,
            observations: vec![observation],
            provenance,
        })
        .expect("fixture claim inserts");
    NormalizedPack::new(
        "fchem-registry-round-trip",
        "fchem-registry-bd-043-06-test",
        record_set,
        "CC0-1.0 test fixture",
        claims,
        Vec::new(),
        Vec::new(),
    )
    .expect("carrier pack admits")
}

fn record_set(rng: &mut Rng) -> RecordSet {
    let tags: Vec<String> = PhaseVocabulary::committed()
        .expect("vocabulary")
        .entries()
        .map(|e| e.tag.clone())
        .collect();
    let target = 2 + rng.below(3) as usize;
    let mut set = RecordSet::new();
    while set.len() < target {
        let chemistry = if rng.below(2) == 0 {
            Chemistry::Formulation(FormulationId::from_full_bytes(rng.bytes32()))
        } else {
            Chemistry::Molecule(MoleculeId::from_full_bytes(rng.bytes32()))
        };
        let phase =
            PhaseTag::parse(&tags[rng.below(tags.len() as u64) as usize]).expect("listed tag");
        let state = MaterialState::new(
            chemistry,
            phase,
            ProcessRouteId::from_full_bytes(rng.bytes32()),
        );
        set.insert(state.id(), state);
    }
    set
}

/// Write every state of `set` into its own pack around `carrier`; returns the pack bytes.
fn write_packs(set: &RecordSet, carrier: &NormalizedPack) -> Vec<(ContentHash, Vec<u8>)> {
    set.values()
        .map(|state| {
            let pack = NormalizedMaterialCardPack::new(state.to_fs_matdb(), carrier.clone())
                .unwrap_or_else(|e| panic!("pack for {}: {e:?}", state.to_fs_matdb()));
            (pack.content_hash(), pack.to_bytes())
        })
        .collect()
}

#[test]
fn matdb_pack_round_trip_honest_arm_replays_bit_identically() {
    let master = master_seed(0x5eed_0043_0006);
    let started = Instant::now();
    let (mut packs, mut written, mut replayed) = (0usize, Vec::new(), Vec::new());
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let set = record_set(&mut rng);
        let set_bytes = encode_set(&set);
        let decoded = decode_set(&set_bytes)
            .unwrap_or_else(|e| panic!("seed {seed}: record set decode: {e}"));
        assert_eq!(
            encode_set(&decoded),
            set_bytes,
            "seed {seed}: record set re-encoding differs"
        );
        for (id, state) in &decoded {
            assert_eq!(*id, state.id(), "seed {seed}: record id");
        }
        let digest = hash_bytes(&set_bytes);
        let carrier = carrier_pack(digest);
        for ((hash, bytes), state) in write_packs(&set, &carrier).into_iter().zip(set.values()) {
            let replay = NormalizedMaterialCardPack::from_bytes_verified(hash, &bytes)
                .unwrap_or_else(|e| {
                    panic!("seed {seed}: pack {} does not verify: {e:?}", hash.to_hex())
                });
            let again = replay.to_bytes();
            if let Some(at) = first_difference(&bytes, &again) {
                panic!(
                    "seed {seed}: pack for {} re-encodes differently at byte {at}",
                    state.to_fs_matdb()
                );
            }
            assert_eq!(replay.content_hash(), hash, "seed {seed}");
            let back = MaterialState::from_fs_matdb(replay.card().id())
                .unwrap_or_else(|e| panic!("seed {seed}: state read-back: {e}"));
            assert_eq!(&back, state, "seed {seed}: state read back differs");
            assert_eq!(back.id(), state.id(), "seed {seed}");
            assert_eq!(
                replay.claims_pack().source_artifact(),
                digest,
                "seed {seed}"
            );
            written.extend_from_slice(&bytes);
            replayed.extend_from_slice(&again);
            packs += 1;
        }
    }
    assert!(packs >= 100, "only {packs} packs");
    assert_eq!(written, replayed);
    let line = LogLine::check(BEAD, "matdb-pack-round-trip/honest", started)
        .input("seed", format!("seed:{master}"))
        .input("packs", b3(&written))
        .extra("packs", packs.to_string())
        .extra("bytes", format!("[{},{}]", written.len(), replayed.len()))
        .extra(
            "digests",
            format!(
                "[{},{}]",
                support::json_str(&b3(&written)),
                support::json_str(&b3(&replayed))
            ),
        )
        .render();
    support::emit("bd-043-06-matdb-pack-honest.jsonl", &[line]);
}

#[test]
fn matdb_pack_round_trip_planted_reordered_map_is_caught() {
    let master = master_seed(0x5eed_0043_0006);
    let started = Instant::now();
    let mut caught = 0u64;
    let mut transcript = Vec::new();
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let set = record_set(&mut Rng::new(seed));
        let honest = encode_set(&set);
        let planted = planted_reordered_encode(&set);
        let at = first_difference(&honest, &planted)
            .unwrap_or_else(|| panic!("seed {seed}: non-identical re-encoding not detected"));
        assert!(
            decode_set(&planted).is_err(),
            "seed {seed}: the strict decoder accepted a reordered map"
        );
        // The pack carrying the planted set's digest differs from the honest pack too.
        let honest_packs = write_packs(&set, &carrier_pack(hash_bytes(&honest)));
        let planted_packs = write_packs(&set, &carrier_pack(hash_bytes(&planted)));
        for ((_, h), (_, p)) in honest_packs.iter().zip(&planted_packs) {
            assert!(
                first_difference(h, p).is_some(),
                "seed {seed}: planted pack replayed identically"
            );
        }
        transcript.extend_from_slice(&planted);
        transcript.extend_from_slice(&(at as u64).to_le_bytes());
        caught += 1;
    }
    let line = LogLine::check(BEAD, "matdb-pack-round-trip/planted", started)
        .input("seed", format!("seed:{master}"))
        .input("planted", b3(&transcript))
        .extra("caught", caught.to_string())
        .render();
    support::emit("bd-043-06-matdb-pack-planted.jsonl", &[line]);
}
