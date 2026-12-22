//! BD-032.04 (the §30.1 canonical encoding) and BD-032.05 (`Id<K>`).
//!
//! Green proves: each framing rule holds byte for byte; for 1,000 seeded random values the encoding round-trips to
//! identical bytes, map insertion order never changes the bytes or the id, and changing any one field, the kind or
//! the version changes the bytes and the id; strict decoding refuses non-canonical bytes; the id forms match their
//! patterns, the checkpoint pack-safe form is 81 bytes, and truncated ids are refused. The missing `From<[u8; 8]>` is
//! shown by the `compile_fail` doctest in `src/codec/id.rs` (CGX-04, PD-47).
//! Green does NOT prove: collision resistance of BLAKE3 (assumed), or that a downstream `Canonical` impl encodes every
//! semantic field (each owner bead tests its own impl).

mod support;

use fchem_elements::codec::{
    Canonical, Decoder, Encoder, Id, IdKind, SourceF64, decode, domain_tag, encode, is_valid_kind,
};
use fchem_elements::{Element, Rational, RefusalCode};
use std::collections::BTreeMap;
use std::time::Instant;
use support::Rng;

#[test]
fn document_hash_preserves_the_source_bytes() {
    use fchem_elements::codec::{ContentHash, document_hash};

    // External b3sum on the UTF-8 bytes, including CRLF, the space and the final LF.
    let expected = "3d548efe3b05fae15396b7a324d2de29ebc1394f84e2886e414239dac2d87688";
    let source = "A\r\né \n";
    assert_eq!(
        document_hash(source),
        ContentHash::from_hex(expected).unwrap()
    );
    assert_eq!(document_hash(source), document_hash(source.as_bytes()));
    assert_ne!(document_hash([0xff_u8, 0x00]), document_hash([0xff_u8]));
    assert_ne!(document_hash(source), document_hash("A\né \n"));
    assert_ne!(document_hash(source), document_hash(source.trim_end()));
}

struct FixtureKind;
impl IdKind for FixtureKind {
    const KIND: &'static str = "fixture";
}

struct OtherKind;
impl IdKind for OtherKind {
    const KIND: &'static str = "fixture-b";
}

/// A value exercising every field type: strings, reduced rationals, f64 bits, nested maps, sequences, options,
/// elements and an embedded id.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Fixture {
    name: String,
    ratio: Rational,
    literal: SourceF64,
    counts: BTreeMap<String, i128>,
    nested: BTreeMap<u64, BTreeMap<String, Rational>>,
    sequence: Vec<u32>,
    maybe: Option<i64>,
    element: Element,
    parent: Option<Id<FixtureKind>>,
}

impl Canonical for Fixture {
    type Kind = FixtureKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&self.name);
        e.field(&self.ratio);
        e.field(&self.literal);
        e.field(&self.counts);
        e.field(&self.nested);
        e.field(&self.sequence);
        e.field(&self.maybe);
        e.field(&self.element);
        e.field(&self.parent);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            name: d.field()?,
            ratio: d.field()?,
            literal: d.field()?,
            counts: d.field()?,
            nested: d.field()?,
            sequence: d.field()?,
            maybe: d.field()?,
            element: d.field()?,
            parent: d.field()?,
        })
    }
}

/// The same fields under another kind, and under another version: the tags must separate them.
#[derive(Debug)]
struct OtherKindFixture(Fixture);
impl Canonical for OtherKindFixture {
    type Kind = OtherKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        self.0.encode_fields(e);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Fixture::decode_fields(d).map(Self)
    }
}

#[derive(Debug)]
struct NextVersionFixture(Fixture);
impl Canonical for NextVersionFixture {
    type Kind = FixtureKind;
    const VERSION: u32 = 2;
    fn encode_fields(&self, e: &mut Encoder) {
        self.0.encode_fields(e);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Fixture::decode_fields(d).map(Self)
    }
}

struct CheckpointKind;
impl IdKind for CheckpointKind {
    const KIND: &'static str = "checkpoint";
}
#[derive(Debug, PartialEq, Eq)]
struct CheckpointValue(u64);
impl Canonical for CheckpointValue {
    type Kind = CheckpointKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&self.0);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(d.field()?))
    }
}

fn random_string(rng: &mut Rng) -> String {
    let alphabet: Vec<char> = "abcXYZ019 _-.:é∑\u{1f600}".chars().collect();
    (0..rng.below(12))
        .map(|_| alphabet[rng.below(alphabet.len() as u64) as usize])
        .collect()
}

fn random_rational(rng: &mut Rng) -> Rational {
    let numerator = rng.range(-1_000_000, 1_000_000);
    let denominator = rng.range(1, 1_000_000);
    Rational::new(numerator, denominator).unwrap()
}

fn random_f64(rng: &mut Rng) -> SourceF64 {
    loop {
        let candidate = match rng.below(4) {
            0 => f64::from_bits(rng.next_u64()),
            1 => -0.0,
            2 => rng.range(-1000, 1000) as f64 / 7.0,
            _ => 0.1,
        };
        if let Ok(value) = SourceF64::new(candidate) {
            return value;
        }
    }
}

/// A random fixture and the insertion orders its maps were built in (so the property can rebuild them permuted).
fn random_fixture(rng: &mut Rng) -> Fixture {
    let mut counts = BTreeMap::new();
    for _ in 0..rng.below(6) {
        let wide = i128::from(rng.next_u64() as i64) * i128::from(rng.next_u64() as i64);
        counts.insert(random_string(rng), wide);
    }
    let mut nested = BTreeMap::new();
    for _ in 0..rng.below(4) {
        let mut inner = BTreeMap::new();
        for _ in 0..rng.below(4) {
            inner.insert(random_string(rng), random_rational(rng));
        }
        nested.insert(rng.next_u64(), inner);
    }
    Fixture {
        name: random_string(rng),
        ratio: random_rational(rng),
        literal: random_f64(rng),
        counts,
        nested,
        sequence: (0..rng.below(5)).map(|_| rng.next_u64() as u32).collect(),
        maybe: if rng.below(2) == 0 {
            None
        } else {
            Some(rng.next_u64() as i64)
        },
        element: Element::from_atomic_number(rng.range(1, 118) as u8).unwrap(),
        parent: if rng.below(2) == 0 {
            None
        } else {
            let mut bytes = [0u8; 32];
            for byte in &mut bytes {
                *byte = rng.next_u64() as u8;
            }
            Some(Id::from_full_bytes(bytes))
        },
    }
}

/// Rebuild every map of `value` by inserting its entries in a shuffled order.
fn reinserted(value: &Fixture, rng: &mut Rng) -> Fixture {
    let mut counts: Vec<_> = value.counts.clone().into_iter().collect();
    rng.shuffle(&mut counts);
    let mut nested: Vec<_> = value.nested.clone().into_iter().collect();
    rng.shuffle(&mut nested);
    let nested = nested
        .into_iter()
        .map(|(key, inner)| {
            let mut entries: Vec<_> = inner.into_iter().collect();
            rng.shuffle(&mut entries);
            (key, entries.into_iter().collect())
        })
        .collect();
    Fixture {
        counts: counts.into_iter().collect(),
        nested,
        ..value.clone()
    }
}

/// Every single-field mutation of `value`.
fn mutations(value: &Fixture) -> Vec<(&'static str, Fixture)> {
    let mut out = Vec::new();
    let mut m = value.clone();
    m.name.push('x');
    out.push(("name", m));
    let mut m = value.clone();
    m.ratio = m.ratio.checked_add(Rational::new(1, 3).unwrap()).unwrap();
    out.push(("ratio", m));
    let mut m = value.clone();
    m.literal = SourceF64::new(f64::from_bits(value.literal.to_bits() ^ 1))
        .or_else(|_| SourceF64::new(1.5))
        .unwrap();
    if m.literal == value.literal {
        m.literal = SourceF64::new(2.5).unwrap();
    }
    out.push(("literal", m));
    let mut m = value.clone();
    *m.counts.entry("mutated-key".to_owned()).or_insert(0) += 1;
    out.push(("counts", m));
    let mut m = value.clone();
    m.nested
        .entry(u64::MAX)
        .or_default()
        .insert("k".to_owned(), Rational::ONE);
    out.push(("nested", m));
    let mut m = value.clone();
    m.sequence.push(7);
    out.push(("sequence", m));
    let mut m = value.clone();
    m.maybe = match value.maybe {
        None => Some(0),
        Some(_) => None,
    };
    out.push(("maybe", m));
    let mut m = value.clone();
    m.element = Element::from_atomic_number(value.element.atomic_number() % 118 + 1).unwrap();
    out.push(("element", m));
    let mut m = value.clone();
    m.parent = match value.parent {
        None => Some(Id::from_full_bytes([0u8; 32])),
        Some(_) => None,
    };
    out.push(("parent", m));
    out
}

#[test]
fn framing_rules_hold_byte_for_byte() {
    // Length prefix: a u64 field is its 8-byte LE count (8) then 8 LE bytes.
    let mut e = Encoder::new();
    e.field(&0x0102_0304_0506_0708u64);
    assert_eq!(e.finish(), [8, 0, 0, 0, 0, 0, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1]);

    // A string is its UTF-8 bytes; no locale, no terminator.
    let mut e = Encoder::new();
    e.field(&"é".to_owned());
    assert_eq!(e.finish(), [2, 0, 0, 0, 0, 0, 0, 0, 0xc3, 0xa9]);

    // Rational reduction: 2/4 and 1/2 encode identically, as numerator i128 LE then denominator u128 LE.
    let half = Rational::new(2, 4).unwrap();
    let mut e = Encoder::new();
    e.field(&half);
    let bytes = e.finish();
    assert_eq!(&bytes[..8], &32u64.to_le_bytes());
    assert_eq!(&bytes[8..24], &1i128.to_le_bytes());
    assert_eq!(&bytes[24..40], &2u128.to_le_bytes());

    // Exact f64 bits: 0.1 is its bit pattern; -0.0 and 0.0 differ; NaN and infinities refuse.
    let mut e = Encoder::new();
    e.field(&SourceF64::new(0.1).unwrap());
    assert_eq!(&e.finish()[8..], &0.1f64.to_bits().to_le_bytes());
    assert_ne!(SourceF64::new(0.0).unwrap(), SourceF64::new(-0.0).unwrap());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            SourceF64::new(bad).unwrap_err().code,
            RefusalCode::NonFinite
        );
    }

    // BTreeMap order: insertion order never shows in the bytes.
    let forward: BTreeMap<String, i128> = [("a", 1), ("b", 2), ("c", 3)]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
    let mut backward = BTreeMap::new();
    for (k, v) in [("c", 3), ("b", 2), ("a", 1)] {
        backward.insert(k.to_owned(), v);
    }
    let bytes = |map: &BTreeMap<String, i128>| {
        let mut e = Encoder::new();
        e.field(map);
        e.finish()
    };
    assert_eq!(bytes(&forward), bytes(&backward));

    // The domain tag.
    assert_eq!(domain_tag::<Fixture>(), "org.franken-chemistry.fixture.v1");
    assert_eq!(
        domain_tag::<NextVersionFixture>(),
        "org.franken-chemistry.fixture.v2"
    );
}

#[test]
fn strict_decoding_refuses_non_canonical_bytes() {
    let mut rng = Rng::new(7);
    let value = random_fixture(&mut rng);
    let good = encode(&value);
    assert_eq!(decode::<Fixture>(&good).unwrap(), value);

    let mut trailing = good.clone();
    trailing.push(0);
    let truncated = &good[..good.len() - 1];
    let wrong_tag = encode(&NextVersionFixture(value.clone()));

    // An unreduced rational 2/4.
    let mut unreduced = Encoder::new();
    let mut payload = Vec::new();
    payload.extend_from_slice(&2i128.to_le_bytes());
    payload.extend_from_slice(&4u128.to_le_bytes());
    unreduced.raw(&(payload.len() as u64).to_le_bytes());
    unreduced.raw(&payload);
    let unreduced = unreduced.finish();
    assert_eq!(
        Decoder::new(&unreduced)
            .field::<Rational>()
            .unwrap_err()
            .code,
        RefusalCode::CompositionUnclosed
    );

    // Map keys out of order.
    let mut descending = Vec::new();
    descending.extend_from_slice(&2u64.to_le_bytes());
    for key in [2u64, 1] {
        descending.extend_from_slice(&8u64.to_le_bytes());
        descending.extend_from_slice(&key.to_le_bytes());
        descending.extend_from_slice(&1u64.to_le_bytes());
        descending.push(0);
    }
    let mut framed = (descending.len() as u64).to_le_bytes().to_vec();
    framed.extend_from_slice(&descending);
    assert!(
        Decoder::new(&framed)
            .field::<BTreeMap<u64, bool>>()
            .is_err()
    );

    // A forged element count far beyond the input never allocates; it refuses.
    let mut forged = 8u64.to_le_bytes().to_vec();
    forged.extend_from_slice(&u64::MAX.to_le_bytes());
    assert!(Decoder::new(&forged).field::<Vec<u64>>().is_err());

    for (name, bytes) in [
        ("trailing byte", trailing.as_slice()),
        ("truncated", truncated),
        ("other version's tag", wrong_tag.as_slice()),
    ] {
        assert_eq!(
            decode::<Fixture>(bytes).unwrap_err().code,
            RefusalCode::CompositionUnclosed,
            "{name}"
        );
    }
}

#[test]
fn arbitrary_bytes_never_panic_the_decoder() {
    let mut rng = Rng::new(support::master_seed(0x0b0d_0320_4000_0002));
    for _ in 0..10_000 {
        let length = rng.below(200) as usize;
        let bytes: Vec<u8> = (0..length).map(|_| rng.next_u64() as u8).collect();
        let _ = decode::<Fixture>(&bytes);
    }
}

#[test]
fn property_round_trip_order_independence_and_field_sensitivity() {
    let started = Instant::now();
    let seed = support::master_seed(0x0b0d_0320_4000_0001);
    let mut rng = Rng::new(seed);
    for case in 0..1_000 {
        let value = random_fixture(&mut rng);
        let bytes = encode(&value);
        let decoded: Fixture =
            decode(&bytes).unwrap_or_else(|e| panic!("seed {seed} case {case}: {e} for {value:?}"));
        assert_eq!(
            encode(&decoded),
            bytes,
            "seed {seed} case {case}: re-encode differs"
        );
        assert_eq!(decoded, value, "seed {seed} case {case}");

        let shuffled = reinserted(&value, &mut rng);
        assert_eq!(
            encode(&shuffled),
            bytes,
            "seed {seed} case {case}: insertion order changed the bytes"
        );
        assert_eq!(Id::of(&shuffled), Id::of(&value), "seed {seed} case {case}");

        for (field, changed) in mutations(&value) {
            assert_ne!(
                encode(&changed),
                bytes,
                "seed {seed} case {case}: changing {field} left the bytes unchanged"
            );
            assert_ne!(
                Id::of(&changed),
                Id::of(&value),
                "seed {seed} case {case}: {field}"
            );
        }

        let other_kind = encode(&OtherKindFixture(value.clone()));
        let other_version = encode(&NextVersionFixture(value.clone()));
        assert_ne!(other_kind, bytes, "seed {seed} case {case}: kind");
        assert_ne!(other_version, bytes, "seed {seed} case {case}: version");
        assert_ne!(
            Id::of(&NextVersionFixture(value.clone())).as_bytes(),
            Id::of(&value).as_bytes()
        );
        assert_ne!(
            Id::of(&OtherKindFixture(value)).as_bytes(),
            Id::of(&decoded).as_bytes()
        );
    }
    let line = support::LogLine {
        bead: "BD-032.04",
        journey: None,
        stage: "elements/codec/properties",
        inputs: format!("{{\"seed\":{seed},\"cases\":1000}}"),
        outcome: "\"pass\"".to_owned(),
        refusal: None,
        started,
    };
    support::emit("bd-032.04-codec.jsonl", &[line.render()]);
}

fn is_hex64(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn id_forms_match_their_patterns_and_refuse_truncation() {
    let started = Instant::now();
    let value = random_fixture(&mut Rng::new(11));
    let id = Id::of(&value);
    let display = id.display();
    let pack = id.pack_safe();
    assert!(
        display.strip_prefix("fchem:fixture:").is_some_and(is_hex64),
        "{display}"
    );
    assert!(
        pack.strip_prefix("fchem.fixture.").is_some_and(is_hex64),
        "{pack}"
    );
    assert!(
        pack.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    );
    assert_eq!(Id::<FixtureKind>::from_display(&display).unwrap(), id);
    assert_eq!(Id::<FixtureKind>::from_pack_safe(&pack).unwrap(), id);
    assert_eq!(format!("{id}"), display);

    // The longest §30.2 kind gives an 81-byte pack-safe form, inside the 128-byte xtask cap.
    let checkpoint = Id::of(&CheckpointValue(42));
    assert_eq!(checkpoint.pack_safe().len(), 81);

    // Truncated, re-cased or re-kinded forms refuse (INV-ID-09).
    let short = id.short();
    assert!(short.ends_with('…') && short.len() < display.len());
    for bad in [
        short.clone(),
        display[..display.len() - 48].to_owned(),
        display.to_uppercase(),
        display.replace("fchem:fixture:", "fchem:fixture-b:"),
        format!("{display}0"),
        // The other form is not this form: a pack-safe id is not a display id.
        pack.clone(),
    ] {
        assert!(Id::<FixtureKind>::from_display(&bad).is_err(), "{bad}");
    }
    assert!(Id::<FixtureKind>::from_pack_safe(&display).is_err());

    // Kind validation.
    for good in ["molecule", "checkpoint", "a", "x-9"] {
        assert!(is_valid_kind(good), "{good}");
    }
    for bad in ["", "Molecule", "9x", "a.b", "a:b", "a_b", &"k".repeat(58)] {
        assert!(!is_valid_kind(bad), "{bad}");
    }
    let line = support::LogLine {
        bead: "BD-032.05",
        journey: None,
        stage: "elements/id/forms",
        inputs: format!("{{\"id\":{}}}", support::json_str(&display)),
        outcome: "\"pass\"".to_owned(),
        refusal: None,
        started,
    };
    support::emit("bd-032.05-id.jsonl", &[line.render()]);
}

#[test]
fn full_32_byte_ids_round_trip_and_cgx_04_short_prefix_cannot_be_a_key() {
    // Honest arm (CGX-04): full 32-byte ids are constructed, compared and parsed.
    let mut bytes = [0u8; 32];
    bytes[31] = 1;
    let a: Id<FixtureKind> = Id::from_full_bytes(bytes);
    let b: Id<FixtureKind> = Id::from_full_bytes([0u8; 32]);
    assert_ne!(a, b, "ids differing only in the last byte stay distinct");
    assert_eq!(Id::<FixtureKind>::from_display(&a.display()).unwrap(), a);
    // Planted arm (PD-47): an 8-byte prefix as text refuses at every parser; the type-level arm (no From<[u8; 8]>)
    // is the compile_fail doctest in src/codec/id.rs.
    let prefix = &a.display()[.."fchem:fixture:".len() + 16];
    let refusal = Id::<FixtureKind>::from_display(prefix).unwrap_err();
    assert!(refusal.reason.contains("INV-ID-09"), "{}", refusal.reason);
}
