//! BD-043.01: the content-addressed record store over the §30.1 `Id<K>` encoding with full 32-byte identities.
//!
//! Green proves: every record kind the store holds (StructureRef, MaterialState, UpstreamKey, and a sample kind that
//! carries the §30.1 map, rational and `f64`-bit fields) has 32-byte ids whose display and pack-safe forms round trip;
//! text lookups refuse a short or truncated id; both spellings of a reused upstream key resolve to one record and a
//! conflicting spelling refuses; over seeded random records, encode -> decode -> encode is byte-identical, the store
//! returns the value it was given, and changing any one field changes the id.
//! Green does NOT prove: that BLAKE3 has no collisions (the Sev-0 branch is exercised by planted bytes in the crate's
//! unit tests), nor anything about the owners' hashed contents (FormulationId, ProcessRouteId are interim ids here).

mod support;

use fchem_elements::Rational;
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind, SourceF64};
use fchem_molgraph::MoleculeId;
use fchem_registry::{
    Chemistry, FormulationId, MaterialState, NetworkModelId, PhaseTag, PhaseVocabulary,
    ProcessRouteId, RecordStore, StructureKind, StructureRef, UpstreamKey,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-043.01";
const CASES_PER_KIND: u64 = 1_000;

/// A sample record kind carrying every §30.1 field form: a `BTreeMap`, exact rationals and `f64` source bits.
#[derive(Clone, Debug, PartialEq)]
struct Sample {
    name: String,
    fractions: BTreeMap<String, Rational>,
    literal: SourceF64,
    count: u64,
}

enum SampleKind {}
impl IdKind for SampleKind {
    const KIND: &'static str = "registry-sample";
}

impl Canonical for Sample {
    type Kind = SampleKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.name);
        encoder.field(&self.fractions);
        encoder.field(&self.literal);
        encoder.field(&self.count);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            name: decoder.field()?,
            fractions: decoder.field()?,
            literal: decoder.field()?,
            count: decoder.field()?,
        })
    }
}

fn rational(rng: &mut Rng) -> Rational {
    let numerator = rng.next_u64() as i64 as i128 % 1_000_000_007;
    let denominator = 1 + (rng.next_u64() % 1_000_003) as i128;
    Rational::new(numerator, denominator).expect("non-zero denominator")
}

fn finite_f64(rng: &mut Rng) -> SourceF64 {
    loop {
        if let Ok(value) = SourceF64::new(f64::from_bits(rng.next_u64())) {
            return value;
        }
    }
}

fn sample(rng: &mut Rng) -> Sample {
    // Entries go in in random order; BTreeMap order is what the encoder writes.
    let mut keys: Vec<String> = (0..1 + rng.below(6)).map(|_| rng.ident(12)).collect();
    for i in (1..keys.len()).rev() {
        keys.swap(i, rng.below(i as u64 + 1) as usize);
    }
    let mut fractions = BTreeMap::new();
    for key in keys {
        fractions.insert(key, rational(rng));
    }
    Sample {
        name: rng.ident(20),
        fractions,
        literal: finite_f64(rng),
        count: rng.next_u64(),
    }
}

fn mutate_sample(rng: &mut Rng, base: &Sample) -> Sample {
    let mut changed = base.clone();
    match rng.below(4) {
        0 => changed.name.push('x'),
        1 => {
            let key = changed
                .fractions
                .keys()
                .next()
                .cloned()
                .expect("at least one entry");
            let old = changed.fractions[&key];
            let bumped =
                Rational::new(old.numerator() + 1, old.denominator()).expect("same denominator");
            changed.fractions.insert(key, bumped);
        }
        2 => {
            let bits = changed.literal.to_bits() ^ (1 << rng.below(52));
            changed.literal = SourceF64::new(f64::from_bits(bits))
                .expect("a mantissa flip of a finite value is finite");
        }
        _ => changed.count = changed.count.wrapping_add(1),
    }
    changed
}

fn phase(rng: &mut Rng) -> PhaseTag {
    let tags: Vec<String> = PhaseVocabulary::committed()
        .expect("committed vocabulary passes its record check")
        .entries()
        .map(|e| e.tag.clone())
        .collect();
    PhaseTag::parse(&tags[rng.below(tags.len() as u64) as usize]).expect("a listed tag")
}

fn chemistry(rng: &mut Rng) -> Chemistry {
    if rng.below(2) == 0 {
        Chemistry::Formulation(FormulationId::from_full_bytes(rng.bytes32()))
    } else {
        Chemistry::Molecule(MoleculeId::from_full_bytes(rng.bytes32()))
    }
}

fn structure(kind: StructureKind, bytes: [u8; 32]) -> StructureRef {
    match kind {
        StructureKind::Molecule => StructureRef::molecule(&MoleculeId::from_full_bytes(bytes)),
        StructureKind::RepeatUnit => StructureRef::repeat_unit(&MoleculeId::from_full_bytes(bytes)),
        StructureKind::Network => StructureRef::network(&NetworkModelId::from_full_bytes(bytes)),
        StructureKind::Formulation => {
            StructureRef::formulation(&FormulationId::from_full_bytes(bytes))
        }
        StructureKind::ProcessRoute => {
            StructureRef::process_route(&ProcessRouteId::from_full_bytes(bytes))
        }
    }
}

fn flip_bit(rng: &mut Rng, mut bytes: [u8; 32]) -> [u8; 32] {
    let bit = rng.below(256) as usize;
    bytes[bit / 8] ^= 1 << (bit % 8);
    bytes
}

/// Encode -> decode -> encode, store round trip, both text forms, and "a changed field changes the id" for one value.
fn check_record<T: Canonical + PartialEq + std::fmt::Debug>(seed: u64, value: &T, changed: &T) {
    let bytes = codec::encode(value);
    let decoded: T = codec::decode(&bytes)
        .unwrap_or_else(|e| panic!("seed {seed}: {value:?} does not decode: {e}"));
    let again = codec::encode(&decoded);
    if again != bytes {
        let at = bytes
            .iter()
            .zip(&again)
            .position(|(a, b)| a != b)
            .unwrap_or(bytes.len().min(again.len()));
        panic!(
            "seed {seed}: re-encoding of {value:?} differs at byte {at}:\n{bytes:02x?}\n{again:02x?}"
        );
    }
    let mut store = RecordStore::new();
    let id = store
        .insert(value)
        .unwrap_or_else(|e| panic!("seed {seed}: insert {value:?}: {e}"));
    assert_eq!(id, Id::of(value), "seed {seed}");
    assert_eq!(id.as_bytes().len(), 32);
    assert_eq!(
        store.get::<T>(&id).expect("get").as_ref(),
        Some(value),
        "seed {seed}"
    );
    for text in [id.display(), id.pack_safe()] {
        assert_eq!(
            store.lookup_text::<T::Kind>(&text).expect("full form"),
            Some(bytes.as_slice()),
            "seed {seed}"
        );
    }
    assert_ne!(
        Id::of(changed),
        id,
        "seed {seed}: changing a field of {value:?} to {changed:?} kept the id"
    );
}

fn property_line(stage: &str, seed: u64, digest_of: &[u8], started: Instant) -> String {
    LogLine::check(BEAD, stage, started)
        .input("seed", format!("seed:{seed}"))
        .input("records", b3(digest_of))
        .extra("cases", CASES_PER_KIND.to_string())
        .render()
}

#[test]
fn record_property_encode_decode_encode_and_field_sensitivity_over_every_kind() {
    let master = master_seed(0x5eed_0043_0001);
    let mut lines = Vec::new();
    for kind in [
        "structure",
        "material-state",
        "upstream-key",
        "registry-sample",
    ] {
        let started = Instant::now();
        let mut transcript = Vec::new();
        for index in 0..CASES_PER_KIND {
            let seed = case_seed(master, index ^ (kind.len() as u64) << 32);
            let mut rng = Rng::new(seed);
            match kind {
                "structure" => {
                    let k = StructureKind::ALL[rng.below(5) as usize];
                    let bytes = rng.bytes32();
                    let value = structure(k, bytes);
                    let changed = if rng.below(2) == 0 {
                        structure(k, flip_bit(&mut rng, bytes))
                    } else {
                        let at = StructureKind::ALL
                            .iter()
                            .position(|x| *x == k)
                            .expect("listed");
                        structure(
                            StructureKind::ALL[(at + 1 + rng.below(4) as usize) % 5],
                            bytes,
                        )
                    };
                    transcript.extend(codec::encode(&value));
                    check_record(seed, &value, &changed);
                }
                "material-state" => {
                    let value = MaterialState::new(
                        chemistry(&mut rng),
                        phase(&mut rng),
                        ProcessRouteId::from_full_bytes(rng.bytes32()),
                    );
                    let changed = match rng.below(3) {
                        0 => MaterialState::new(
                            chemistry(&mut rng),
                            value.phase().clone(),
                            *value.process(),
                        ),
                        1 => {
                            let mut other = phase(&mut rng);
                            while other == *value.phase() {
                                other = phase(&mut rng);
                            }
                            MaterialState::new(*value.chemistry(), other, *value.process())
                        }
                        _ => MaterialState::new(
                            *value.chemistry(),
                            value.phase().clone(),
                            ProcessRouteId::from_full_bytes(flip_bit(
                                &mut rng,
                                *value.process().as_bytes(),
                            )),
                        ),
                    };
                    transcript.extend(codec::encode(&value));
                    check_record(seed, &value, &changed);
                }
                "upstream-key" => {
                    let value =
                        UpstreamKey::new(&rng.ident(40), &rng.ident(40)).expect("identifiers");
                    let changed = if rng.below(2) == 0 {
                        UpstreamKey::new(&format!("{}x", value.source()), value.compiled())
                    } else {
                        UpstreamKey::new(value.source(), &format!("{}x", value.compiled()))
                    }
                    .expect("identifiers");
                    transcript.extend(codec::encode(&value));
                    check_record(seed, &value, &changed);
                }
                _ => {
                    let value = sample(&mut rng);
                    let changed = mutate_sample(&mut rng, &value);
                    transcript.extend(codec::encode(&value));
                    check_record(seed, &value, &changed);
                }
            }
        }
        lines.push(property_line(
            &format!("record/property/{kind}"),
            master,
            &transcript,
            started,
        ));
    }
    support::emit("bd-043-01-record-property.jsonl", &lines);
}

#[test]
fn record_unit_ids_are_32_bytes_and_short_forms_are_refused_as_keys() {
    let started = Instant::now();
    let mut store = RecordStore::new();
    let structure = StructureRef::network(&NetworkModelId::from_full_bytes([0x5a; 32]));
    let id = store.insert(&structure).expect("insert");
    assert_eq!(id.as_bytes().len(), 32);
    let display = id.display();
    assert!(
        display.starts_with("fchem:structure:") && display.len() == "fchem:structure:".len() + 64
    );
    let pack_safe = id.pack_safe();
    assert!(
        pack_safe.starts_with("fchem.structure.")
            && pack_safe.len() == "fchem.structure.".len() + 64
    );
    assert_eq!(Id::from_display(&display).ok(), Some(id));
    assert_eq!(Id::from_pack_safe(&pack_safe).ok(), Some(id));

    // Every shorter spelling refuses: the human short form, an 8-byte prefix, 63 hex digits.
    let short_forms = [
        id.short(),
        format!(
            "fchem:structure:{}",
            &display["fchem:structure:".len()..][..16]
        ),
        display[..display.len() - 1].to_owned(),
        format!(
            "fchem.structure.{}",
            &pack_safe["fchem.structure.".len()..][..16]
        ),
    ];
    for text in &short_forms {
        let refusal = store
            .lookup_text::<fchem_registry::StructureTag>(text)
            .expect_err("a short form must not be a key");
        assert_eq!(
            refusal.code().map(|c| c.as_str()),
            Some("FCHEM-ID-COMPOSITION-UNCLOSED"),
            "{text}"
        );
    }
    assert!(
        store
            .lookup_text::<fchem_registry::StructureTag>(&display)
            .expect("full")
            .is_some()
    );

    // A truncated hash inside a record's bytes is refused on decode (INV-ID-09).
    let mut bytes = codec::encode(&structure);
    let len = bytes.len();
    bytes.truncate(len - 1);
    let frame_at = len - 8 - 32; // the 32-byte hash frame's length prefix
    bytes[frame_at..frame_at + 8].copy_from_slice(&31u64.to_le_bytes());
    let err = codec::decode::<StructureRef>(&bytes).expect_err("a 31-byte hash must refuse");
    assert_eq!(err.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");

    let line = LogLine::check(BEAD, "record/unit/full-width-keys", started)
        .input("record", b3(&codec::encode(&structure)))
        .extra("short_forms_refused", short_forms.len().to_string())
        .render();
    support::emit("bd-043-01-record-unit.jsonl", &[line]);
}

#[test]
fn record_unit_both_spellings_of_a_reused_key_resolve_to_one_record() {
    let started = Instant::now();
    let mut store = RecordStore::new();
    let id = store
        .record_upstream_key(
            "glass_transition_temperature",
            "glass-transition-temperature",
        )
        .expect("record both spellings");
    let (by_source, key) = store
        .resolve_upstream_key("glass_transition_temperature")
        .unwrap()
        .unwrap();
    let (by_compiled, _) = store
        .resolve_upstream_key("glass-transition-temperature")
        .unwrap()
        .unwrap();
    assert_eq!((by_source, by_compiled), (id, id));
    assert_eq!(
        (key.source(), key.compiled()),
        (
            "glass_transition_temperature",
            "glass-transition-temperature"
        )
    );
    assert_eq!(store.len(), 1);
    // Recording it again is a no-op.
    assert_eq!(
        store.record_upstream_key(
            "glass_transition_temperature",
            "glass-transition-temperature"
        ),
        Ok(id)
    );

    // Planted: the source spelling offered again with another compiled name refuses and changes nothing.
    let seal = store.seal();
    let refused = store
        .record_upstream_key("glass_transition_temperature", "tg")
        .expect_err("one spelling cannot name two records");
    assert_eq!(
        refused.code().map(|c| c.as_str()),
        Some("FCHEM-ID-SOURCE-AMBIGUOUS")
    );
    assert_eq!((store.len(), store.seal()), (1, seal));
    assert!(store.resolve_upstream_key("tg").unwrap().is_none());

    let line = LogLine::check(BEAD, "record/unit/key-spelling-drift", started)
        .input("record", b3(&codec::encode(&key)))
        .extra(
            "planted_refusal",
            support::json_str("FCHEM-ID-SOURCE-AMBIGUOUS"),
        )
        .render();
    support::emit("bd-043-01-key-spelling.jsonl", &[line]);
}
