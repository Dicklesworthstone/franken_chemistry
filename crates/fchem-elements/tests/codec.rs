use fchem_elements::codec::{
    Canonical, Encoder, Id, IdKind, MAX_CANONICAL_BYTES, MAX_CANONICAL_DEPTH, MAX_CANONICAL_FIELDS,
    Value, canonical_bytes, decode,
};
use fchem_elements::{Rational, RefusalCode, Result};
use std::collections::BTreeMap;

struct Recipe;
impl IdKind for Recipe {
    const KIND: &'static str = "formulation";
}
struct Route;
impl IdKind for Route {
    const KIND: &'static str = "route";
}
struct RecipeV2;
impl IdKind for RecipeV2 {
    const KIND: &'static str = "formulation";
    const VERSION: u32 = 2;
}
struct Checkpoint;
impl IdKind for Checkpoint {
    const KIND: &'static str = "checkpoint";
}

fn frame(tag: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = vec![tag];
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

#[test]
fn framing_matches_independent_little_endian_vectors_and_preserves_types() {
    assert_eq!(canonical_bytes("abc").unwrap(), frame(2, b"abc"));
    assert_eq!(
        canonical_bytes(&513u64).unwrap(),
        frame(3, &[1, 2, 0, 0, 0, 0, 0, 0])
    );
    assert_ne!(
        canonical_bytes("abc").unwrap(),
        canonical_bytes(b"abc").unwrap()
    );
    assert_ne!(
        canonical_bytes(&1u64).unwrap(),
        canonical_bytes(&1i128).unwrap()
    );

    let first = Value::Sequence(vec![Value::Text("ab".into()), Value::Text("c".into())]);
    let second = Value::Sequence(vec![Value::Text("a".into()), Value::Text("bc".into())]);
    assert_ne!(
        canonical_bytes(&first).unwrap(),
        canonical_bytes(&second).unwrap()
    );
    let record = Value::Record {
        schema: "fixture.v1".into(),
        fields: vec![first.clone()],
    };
    assert_ne!(
        canonical_bytes(&record).unwrap(),
        canonical_bytes(&first).unwrap()
    );
}

#[test]
fn reduced_rationals_have_one_encoding_and_alternative_encodings_refuse() {
    let a = Rational::new(2, 4).unwrap();
    let b = Rational::new(-3, -6).unwrap();
    assert_eq!(canonical_bytes(&a).unwrap(), canonical_bytes(&b).unwrap());
    let mut payload = Vec::from(2i128.to_le_bytes());
    payload.extend_from_slice(&4u128.to_le_bytes());
    assert!(decode(&frame(5, &payload)).is_err());
    for (n, d) in [(0i128, 7u128), (1, 0), (1, u128::MAX)] {
        let mut payload = Vec::from(n.to_le_bytes());
        payload.extend_from_slice(&d.to_le_bytes());
        assert!(decode(&frame(5, &payload)).is_err(), "{n}/{d}");
    }
    let extreme = Rational::new(i128::MIN, i128::MAX).unwrap();
    assert_eq!(
        decode(&canonical_bytes(&extreme).unwrap()).unwrap(),
        Value::Rational(extreme)
    );
}

#[test]
fn finite_source_literals_preserve_exact_bits_including_signed_zero() {
    for bits in [
        0,
        1u64 << 63,
        1,
        f64::MAX.to_bits(),
        f64::MIN.to_bits(),
        0.1f64.to_bits(),
    ] {
        let encoded = canonical_bytes(&f64::from_bits(bits)).unwrap();
        assert_eq!(encoded, frame(6, &bits.to_le_bytes()));
        assert_eq!(decode(&encoded).unwrap(), Value::FloatBits(bits));
    }
    assert_ne!(
        canonical_bytes(&0.0f64).unwrap(),
        canonical_bytes(&-0.0f64).unwrap()
    );
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            canonical_bytes(&value).unwrap_err().code,
            RefusalCode::NonFinite
        );
        assert_eq!(
            decode(&frame(6, &value.to_bits().to_le_bytes()))
                .unwrap_err()
                .code,
            RefusalCode::NonFinite
        );
    }
}

#[test]
fn maps_are_ordered_and_noncanonical_key_order_or_duplicates_refuse() {
    let forward: BTreeMap<_, _> = [("a".into(), 1u64), ("b".into(), 2)].into();
    let reverse: BTreeMap<_, _> = [("b".into(), 2u64), ("a".into(), 1)].into();
    assert_eq!(
        canonical_bytes(&forward).unwrap(),
        canonical_bytes(&reverse).unwrap()
    );
    for keys in [["b", "a"], ["a", "a"]] {
        let mut payload = Vec::new();
        for key in keys {
            payload.extend(canonical_bytes(key).unwrap());
            payload.extend(canonical_bytes(&0u64).unwrap());
        }
        assert!(decode(&frame(10, &payload)).is_err());
    }
    assert!(decode(&frame(10, &canonical_bytes("missing-value").unwrap())).is_err());
}

fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn generated(seed: &mut u64, depth: usize) -> Value {
    let value = random(seed);
    match value % if depth == 0 { 6 } else { 9 } {
        0 => Value::Text(format!("source-{:x}-α", value)),
        1 => Value::Bytes(value.to_le_bytes().to_vec()),
        2 => Value::Rational(
            Rational::new(
                i128::from(value as i64),
                i128::from(random(seed) % 10_000 + 1),
            )
            .unwrap(),
        ),
        3 => Value::FloatBits(value & 0xffef_ffff_ffff_ffff), // exponent cannot be all ones
        4 => Value::Integer(i128::from(value as i64)),
        5 => Value::Boolean(value & 1 != 0),
        6 => Value::Sequence((0..3).map(|_| generated(seed, depth - 1)).collect()),
        7 => {
            let mut map = BTreeMap::new();
            for key in ["z", "a", "m"] {
                map.insert(key.into(), generated(seed, depth - 1));
            }
            Value::Map(map)
        }
        _ => Value::Record {
            schema: "fixture.nested.v1".into(),
            fields: vec![generated(seed, depth - 1)],
        },
    }
}

#[test]
fn thousand_seeded_nested_records_round_trip_and_rehash_without_losing_fields() {
    const SEED: u64 = 0x6361_6e6f_6e69_6361;
    let mut state = SEED;
    for case in 0..1_000 {
        let value = Value::Record {
            schema: "fixture.v1".into(),
            fields: vec![generated(&mut state, 3)],
        };
        let bytes = canonical_bytes(&value).unwrap();
        let decoded = decode(&bytes).unwrap();
        assert_eq!(decoded, value, "seed={SEED} case={case}");
        assert_eq!(
            canonical_bytes(&decoded).unwrap(),
            bytes,
            "seed={SEED} case={case}"
        );
        let id = Id::<Recipe>::of(&value).unwrap();
        assert_eq!(
            Id::<Recipe>::of(&decoded).unwrap(),
            id,
            "seed={SEED} case={case}"
        );
        let changed = Value::Record {
            schema: "fixture.v1".into(),
            fields: vec![decoded, Value::Unsigned(case)],
        };
        assert_ne!(
            Id::<Recipe>::of(&changed).unwrap(),
            id,
            "seed={SEED} case={case}"
        );
    }
}

#[test]
fn full_id_forms_parse_and_wrong_or_truncated_identities_refuse() {
    let id = Id::<Checkpoint>::of("record").unwrap();
    assert_eq!(id.pack_safe().len(), 81);
    assert_eq!(Id::<Checkpoint>::parse(&id.display()).unwrap(), id);
    assert_eq!(Id::<Checkpoint>::parse(&id.pack_safe()).unwrap(), id);
    assert_eq!(Id::<Checkpoint>::from_bytes(id.full_bytes()).unwrap(), id);
    assert!(id.matches("record").unwrap());
    assert!(!id.matches("changed").unwrap());
    let digest = &id.display()["fchem:checkpoint:".len()..];
    for malformed in [
        digest.to_owned(),
        format!("fchem:checkpoint:{}", &digest[..16]),
        format!("fchem:checkpoint:{}", digest.to_uppercase()),
        format!("fchem:checkpoint:{}0", digest),
        format!("fchem:route:{digest}"),
        format!("fchem:checkpoint.{digest}"),
        format!(" fchem:checkpoint:{digest}"),
        format!("fchem:checkpoint:{digest}\n"),
        format!("fchem:checkpoint:{}g", &digest[..63]),
    ] {
        assert!(
            Id::<Checkpoint>::parse(&malformed).is_err(),
            "{malformed:?}"
        );
    }
}

#[test]
fn kind_version_and_record_schema_are_separate_identity_domains() {
    let recipe = Id::<Recipe>::of("same").unwrap();
    let route = Id::<Route>::of("same").unwrap();
    let next_version = Id::<RecipeV2>::of("same").unwrap();
    assert_ne!(recipe.full_bytes(), route.full_bytes());
    assert_ne!(recipe.full_bytes(), next_version.full_bytes());
    let expected =
        fs_blake3::hash_domain("org.franken-chemistry.formulation.v1", &frame(2, b"same"));
    assert_eq!(recipe.as_bytes(), expected.as_bytes());
    let a = Value::Record {
        schema: "one.v1".into(),
        fields: vec![],
    };
    let b = Value::Record {
        schema: "two.v1".into(),
        fields: vec![],
    };
    assert_ne!(Id::<Recipe>::of(&a).unwrap(), Id::<Recipe>::of(&b).unwrap());
    struct Invalid;
    impl IdKind for Invalid {
        const KIND: &'static str = "route.v2";
    }
    assert!(Id::<Invalid>::from_bytes([0; 32]).is_err());
    struct VersionZero;
    impl IdKind for VersionZero {
        const KIND: &'static str = "route";
        const VERSION: u32 = 0;
    }
    assert!(Id::<VersionZero>::of("record").is_err());
}

#[test]
fn hostile_lengths_tags_scalars_and_trailing_data_refuse() {
    for bytes in [
        vec![],
        vec![2],
        frame(99, b""),
        frame(3, &[0; 7]),
        frame(7, &[2]),
        frame(2, &[0xff]),
        frame(9, &[]),
        frame(9, &frame(3, &[0; 8])),
    ] {
        assert!(decode(&bytes).is_err(), "{bytes:?}");
    }
    let mut bytes = vec![2];
    bytes.extend_from_slice(&u64::MAX.to_le_bytes());
    assert!(decode(&bytes).is_err());
    let mut bytes = canonical_bytes("value").unwrap();
    bytes.push(0);
    assert!(decode(&bytes).is_err());
    let valid = canonical_bytes(&Value::Sequence(vec![
        Value::Text("a".into()),
        Value::Integer(42),
    ]))
    .unwrap();
    for prefix in 0..valid.len() {
        assert!(decode(&valid[..prefix]).is_err(), "prefix={prefix}");
    }
}

#[test]
fn byte_field_and_depth_limits_apply_before_accepting_records() {
    assert!(canonical_bytes(&vec![0u8; MAX_CANONICAL_BYTES][..]).is_err());
    assert!(decode(&vec![0; MAX_CANONICAL_BYTES + 1]).is_err());
    assert!(canonical_bytes(&vec![true; MAX_CANONICAL_FIELDS]).is_err());
    let mut nested = Value::Boolean(true);
    for _ in 0..MAX_CANONICAL_DEPTH {
        nested = Value::Sequence(vec![nested]);
    }
    let bytes = canonical_bytes(&nested).unwrap();
    assert_eq!(decode(&bytes).unwrap(), nested);
    nested = Value::Sequence(vec![nested]);
    assert!(canonical_bytes(&nested).is_err());
    assert!(decode(&frame(8, &bytes)).is_err());
}

#[test]
fn invalid_custom_encoders_refuse_and_failed_writes_are_transactional() {
    struct Empty;
    impl Canonical for Empty {
        fn encode(&self, _: &mut Encoder) -> Result<()> {
            Ok(())
        }
    }
    struct Two;
    impl Canonical for Two {
        fn encode(&self, e: &mut Encoder) -> Result<()> {
            e.text("one")?;
            e.text("two")
        }
    }
    assert!(canonical_bytes(&Empty).is_err());
    assert!(Id::<Recipe>::of(&Two).is_err());
    let mut e = Encoder::new();
    e.text("retained").unwrap();
    assert!(
        e.record("broken.v1", |e| {
            e.u64(7)?;
            e.f64(f64::NAN)
        })
        .is_err()
    );
    assert!(e.value(&Two).is_err());
    assert_eq!(e.finish().unwrap(), canonical_bytes("retained").unwrap());
}
