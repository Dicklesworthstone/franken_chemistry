//! Crate-internal §30.1 canonical encoding for claim records, built on `fchem_elements::codec`.
//!
//! The bytes are exactly the shared codec's: a framed domain tag `org.franken-chemistry.<kind>.v<n>`, then framed
//! fields written with [`Encoder`]; identities are BLAKE3 over the framed fields keyed by the tag, as [`Id::of`]
//! computes them. The decoder is this crate's own because a decode is a cross-pass boundary (G-CLM-02): it must be
//! able to refuse a forged positive colour with `FCHEM-CLM-RAW-COLOR`, which the shared codec's closed refusal type
//! cannot carry. Every decode also re-encodes and refuses unless the bytes are reproduced exactly, so decode followed
//! by encode is the identity.

use crate::origin::IngestCapability;
use crate::refusal::{Refusal, Result};
use fchem_elements::codec::{DOMAIN_PREFIX, Decoder, Encoder, Field, Id, IdKind};

/// What a decode may accept beyond plain bytes: only the ingest capability turns bytes into a `Measured` origin.
#[derive(Clone, Copy, Default)]
pub(crate) struct DecodeCtx<'a> {
    pub(crate) ingest: Option<&'a IngestCapability>,
}

pub(crate) trait ClaimCodec: Sized {
    const KIND: &'static str;
    const VERSION: u32;
    fn encode_fields(&self, encoder: &mut Encoder);
    fn decode_fields(decoder: &mut Decoder<'_>, ctx: DecodeCtx<'_>) -> Result<Self>;
}

pub(crate) fn domain_tag<T: ClaimCodec>() -> String {
    format!("{DOMAIN_PREFIX}{}.v{}", T::KIND, T::VERSION)
}

pub(crate) fn encode<T: ClaimCodec>(value: &T) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.str_field(&domain_tag::<T>());
    value.encode_fields(&mut encoder);
    encoder.finish()
}

/// The identity of `value`: BLAKE3 over its framed fields keyed by its domain tag, exactly as `Id::of` hashes a
/// `fchem_elements::codec::Canonical` value.
pub(crate) fn identity<T: ClaimCodec, K: IdKind>(value: &T) -> Id<K> {
    let mut encoder = Encoder::new();
    value.encode_fields(&mut encoder);
    let hash = fs_blake3::hash_domain(&domain_tag::<T>(), &encoder.finish());
    Id::from_full_bytes(*hash.as_bytes())
}

pub(crate) fn decode<T: ClaimCodec>(bytes: &[u8], ctx: DecodeCtx<'_>) -> Result<T> {
    let mut decoder = Decoder::new(bytes);
    let tag: String = decoder.field()?;
    let expected = domain_tag::<T>();
    if tag != expected {
        return Err(Refusal::malformed(&format!(
            "domain tag {tag:?} is not the expected {expected:?}"
        )));
    }
    let value = T::decode_fields(&mut decoder, ctx)?;
    decoder.finish()?;
    if encode(&value) != bytes {
        return Err(Refusal::malformed(
            "the bytes are not the canonical encoding of the value they decode to",
        ));
    }
    Ok(value)
}

/// A nested value's complete encoding, framed as one field.
pub(crate) struct Nested(pub(crate) Vec<u8>);

impl Field for Nested {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.rest().to_vec()))
    }
}

pub(crate) fn put<T: ClaimCodec>(encoder: &mut Encoder, value: &T) {
    encoder.field(&Nested(encode(value)));
}

pub(crate) fn get<T: ClaimCodec>(decoder: &mut Decoder<'_>, ctx: DecodeCtx<'_>) -> Result<T> {
    let Nested(bytes) = decoder.field()?;
    decode(&bytes, ctx)
}

/// An `f64` written as its exact IEEE-754 bits. Unlike `SourceF64`, non-finite values are allowed: envelope bounds
/// and dispersions legitimately hold infinities.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bits(pub(crate) f64);

impl Field for Bits {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.to_bits().to_le_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(f64::from_bits(u64::from_le_bytes(decoder.raw()?))))
    }
}

impl PartialEq for Bits {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

pub(crate) fn get_bits(decoder: &mut Decoder<'_>) -> Result<f64> {
    Ok(decoder.field::<Bits>()?.0)
}

pub(crate) fn tag(decoder: &mut Decoder<'_>) -> Result<u8> {
    Ok(decoder.field::<u8>()?)
}

pub(crate) fn bad_tag(what: &str, tag: u8) -> Refusal {
    Refusal::malformed(&format!("{what} tag {tag} is not one this encoder writes"))
}
