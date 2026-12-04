//! Historical schemas retain their bytes and IDs; version-aware decoding never migrates a stored record.

use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};

struct Kind;
impl IdKind for Kind {
    const KIND: &'static str = "version-test";
}

#[derive(Debug, PartialEq, Eq)]
struct Legacy(u32);
impl Canonical for Legacy {
    type Kind = Kind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.field()?))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Versioned {
    Legacy(u32),
    Current(u32, String),
}
impl Canonical for Versioned {
    type Kind = Kind;
    const VERSION: u32 = 2;
    fn schema_version(&self) -> u32 {
        match self {
            Self::Legacy(_) => 1,
            Self::Current(..) => 2,
        }
    }
    fn encode_fields(&self, encoder: &mut Encoder) {
        match self {
            Self::Legacy(value) => encoder.field(value),
            Self::Current(value, detail) => {
                encoder.field(value);
                encoder.field(detail);
            }
        }
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self::Current(decoder.field()?, decoder.field()?))
    }
    fn decode_version(version: u32, decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        match version {
            1 => Ok(Self::Legacy(decoder.field()?)),
            2 => Self::decode_fields(decoder),
            _ => Err(codec::malformed("unsupported fixture version")),
        }
    }
}

fn with_tag(tag: &str) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.str_field(tag);
    encoder.field(&42u32);
    encoder.finish()
}

#[test]
fn fixed_version_and_historical_bytes_and_ids_are_unchanged() {
    // Independently framed v1 fixture: 37-byte tag, 4-byte u32 field, value 42.
    let pinned =
        b"\x25\0\0\0\0\0\0\0org.franken-chemistry.version-test.v1\x04\0\0\0\0\0\0\0\x2a\0\0\0";
    let legacy = Legacy(42);
    let historical: Versioned = codec::decode(pinned).unwrap();
    assert_eq!(historical, Versioned::Legacy(42));
    assert_eq!(codec::encode(&legacy), pinned);
    assert_eq!(codec::encode(&historical), pinned);
    assert_eq!(Id::of(&legacy), Id::of(&historical));
    assert_eq!(
        codec::domain_tag::<Versioned>(),
        "org.franken-chemistry.version-test.v2"
    );
    assert_eq!(
        codec::domain_tag_for(&historical),
        "org.franken-chemistry.version-test.v1"
    );
    let current = Versioned::Current(42, "explicit new field".to_owned());
    let bytes = codec::encode(&current);
    assert_eq!(codec::decode::<Versioned>(&bytes).unwrap(), current);
    assert_ne!(Id::of(&current), Id::of(&historical));
    assert!(codec::decode::<Legacy>(&bytes).is_err());
}

#[test]
fn unsupported_kinds_versions_and_noncanonical_tags_refuse() {
    for tag in [
        "org.franken-chemistry.other.v1",
        "org.franken-chemistry.version-test.v0",
        "org.franken-chemistry.version-test.v3",
        "org.franken-chemistry.version-test.v01",
        "org.franken-chemistry.version-test.v+1",
        "org.franken-chemistry.version-test.v 1",
        "org.franken-chemistry.version-test.v4294967296",
        "org.franken-chemistry.version-test.v1.extra",
        "org.franken-chemistry.version-test.v",
    ] {
        assert!(codec::decode::<Versioned>(&with_tag(tag)).is_err(), "{tag}");
        assert!(codec::decode::<Legacy>(&with_tag(tag)).is_err(), "{tag}");
    }
    let mut trailing = codec::encode(&Versioned::Legacy(42));
    trailing.push(0);
    assert!(codec::decode::<Versioned>(&trailing).is_err());
    // A fixed-version consumer does not gain support for older versions from the generic decoder.
    assert!(codec::decode::<Legacy>(&with_tag("org.franken-chemistry.version-test.v2")).is_err());
}

#[test]
fn a_decoder_that_silently_migrates_the_record_is_rejected() {
    struct Migrating;
    impl Canonical for Migrating {
        type Kind = Kind;
        const VERSION: u32 = 2;
        fn encode_fields(&self, encoder: &mut Encoder) {
            encoder.field(&42u32);
        }
        fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
            let _: u32 = decoder.field()?;
            Ok(Self)
        }
        fn decode_version(_: u32, decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
            Self::decode_fields(decoder)
        }
    }
    assert!(codec::decode::<Migrating>(&codec::encode(&Legacy(42))).is_err());
}
