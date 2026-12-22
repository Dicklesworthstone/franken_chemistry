//! The §30.1 canonical encoding (BD-032.04; OPEN-SUB-07: the codec lives in this crate).
//!
//! An encoding is the domain tag `org.franken-chemistry.<kind>.v<n>` followed by the value's fields, in the order its
//! [`Canonical`] impl writes them. Every field is framed by a little-endian `u64` byte count. Map entries are written in
//! `BTreeMap` key order, designed quantities as reduced exact rationals, source literals as exact `f64` bits. There is
//! no locale, no float formatting and no implicit unit. Codecs are in-house and std-only (§47.1).
//!
//! Decoding is strict: it accepts only bytes this encoder could have produced (reduced rationals, ascending map keys,
//! finite source literals, exact frame lengths, no trailing bytes), so decode followed by encode is the identity.
//! A malformed encoding refuses `FCHEM-ID-COMPOSITION-UNCLOSED`, this crate's code for malformed exact encodings.

pub mod bound;
mod id;
pub mod properties;

/// Full digest used by input declarations and [`Id::content_hash`].
pub use fs_blake3::ContentHash;
pub use id::{Id, IdKind, is_valid_kind};

use crate::{Element, Rational, Refusal, RefusalCode, Result};
use std::collections::BTreeMap;

/// Prefix of every domain tag (§30.1).
pub const DOMAIN_PREFIX: &str = "org.franken-chemistry.";

/// Fingerprint the exact bytes of a source, including line endings and trailing whitespace.
/// Recipe and weighing reports carry this beside the canonical formulation identity.
pub fn document_hash(source: impl AsRef<[u8]>) -> ContentHash {
    fs_blake3::hash_bytes(source.as_ref())
}

/// A value with a canonical encoding and a content identity of kind `Kind`.
///
/// Implementors write and read their fields in one fixed order with [`Encoder::field`] and [`Decoder::field`] (or the
/// nested forms). Two values are equal exactly when their encodings are equal; an impl that drops a field from the
/// encoding breaks that and the field-sensitivity property in `tests/codec.rs` catches it.
pub trait Canonical: Sized {
    /// The identity kind; its `KIND` is the `<kind>` of the domain tag.
    type Kind: IdKind;
    /// The schema version `<n>` of the domain tag. Bump it whenever the field layout changes.
    const VERSION: u32;
    /// The version of this value's encoding. Fixed-version records use [`Self::VERSION`].
    ///
    /// A record retaining historical schemas may override this together with [`Self::decode_version`]. Each
    /// accepted value must re-encode under the same version it was read from; decoding never upgrades a record.
    fn schema_version(&self) -> u32 {
        Self::VERSION
    }
    /// Write every field, in a fixed order.
    fn encode_fields(&self, encoder: &mut Encoder);
    /// Read every field, in the same order, refusing anything [`Canonical::encode_fields`] could not have written.
    fn decode_fields(decoder: &mut Decoder<'_>) -> Result<Self>;
    /// Read fields under an explicitly supported schema. The default accepts only [`Self::VERSION`].
    fn decode_version(version: u32, decoder: &mut Decoder<'_>) -> Result<Self> {
        if version != Self::VERSION {
            return Err(malformed(&format!(
                "schema version {version} is not the expected {}",
                Self::VERSION
            )));
        }
        Self::decode_fields(decoder)
    }
}

/// `org.franken-chemistry.<kind>.v<n>` for `T`.
pub fn domain_tag<T: Canonical>() -> String {
    versioned_domain_tag::<T>(T::VERSION)
}

/// The domain tag of this value, including its retained historical version when applicable.
pub fn domain_tag_for<T: Canonical>(value: &T) -> String {
    versioned_domain_tag::<T>(value.schema_version())
}

fn versioned_domain_tag<T: Canonical>(version: u32) -> String {
    format!("{DOMAIN_PREFIX}{}.v{}", <T::Kind as IdKind>::KIND, version)
}

/// The complete canonical encoding: the framed domain tag, then the framed fields.
pub fn encode<T: Canonical>(value: &T) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.str_field(&domain_tag_for(value));
    value.encode_fields(&mut encoder);
    encoder.finish()
}

/// The framed fields alone, without the domain tag; [`Id::of`] hashes these under the tag as BLAKE3 domain.
pub fn encode_fields<T: Canonical>(value: &T) -> Vec<u8> {
    let mut encoder = Encoder::new();
    value.encode_fields(&mut encoder);
    encoder.finish()
}

/// Decode a complete canonical encoding of `T`, refusing a different domain tag or any trailing byte.
pub fn decode<T: Canonical>(bytes: &[u8]) -> Result<T> {
    let mut decoder = Decoder::new(bytes);
    let tag: String = decoder.field()?;
    let prefix = format!("{DOMAIN_PREFIX}{}.v", <T::Kind as IdKind>::KIND);
    let version = tag
        .strip_prefix(&prefix)
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|version| tag == versioned_domain_tag::<T>(*version))
        .ok_or_else(|| {
            malformed(&format!(
                "domain tag {tag:?} has the wrong kind or a non-canonical version"
            ))
        })?;
    let value = T::decode_version(version, &mut decoder)?;
    decoder.finish()?;
    if value.schema_version() != version {
        return Err(malformed(
            "decoded record would re-encode under a different schema version",
        ));
    }
    Ok(value)
}

/// A finite `f64` source literal, encoded as its exact IEEE-754 bits (§30.1). Non-finite literals refuse.
///
/// `-0.0` and `0.0` are different literals with different bits and stay distinct.
#[derive(Clone, Copy, Debug)]
pub struct SourceF64(f64);

impl SourceF64 {
    pub fn new(value: f64) -> Result<Self> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(Refusal::new(
                RefusalCode::NonFinite,
                format!("source literal {value} is not finite"),
                "Record a finite source literal; NaN and infinities are not source values.",
            ))
        }
    }

    pub const fn get(self) -> f64 {
        self.0
    }

    pub fn to_bits(self) -> u64 {
        self.0.to_bits()
    }
}

/// Bitwise equality: two literals are equal exactly when their encodings are.
impl PartialEq for SourceF64 {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for SourceF64 {}

/// Writes canonical bytes. Infallible: every value it accepts has exactly one encoding.
#[derive(Debug, Default)]
pub struct Encoder {
    bytes: Vec<u8>,
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Write one framed field.
    pub fn field<F: Field + ?Sized>(&mut self, value: &F) {
        let mut inner = Encoder::new();
        value.encode_payload(&mut inner);
        self.frame(&inner.bytes);
    }

    /// Write a `&str` as one framed field, byte-identical to the [`String`] field, so it decodes as a `String`.
    pub fn str_field(&mut self, value: &str) {
        self.frame(value.as_bytes());
    }

    /// Write a nested canonical value as one framed field holding its complete encoding (tag included).
    pub fn canonical<T: Canonical>(&mut self, value: &T) {
        self.frame(&encode(value));
    }

    /// Write an ordered sequence of nested canonical values (order is significant) as one framed field.
    pub fn canonical_seq<T: Canonical>(&mut self, values: &[T]) {
        let mut inner = Encoder::new();
        inner.raw(&(values.len() as u64).to_le_bytes());
        for value in values {
            inner.canonical(value);
        }
        self.frame(&inner.bytes);
    }

    /// Write a map whose values are nested canonical values, in `BTreeMap` key order, as one framed field.
    pub fn canonical_map<K: Field + Ord, V: Canonical>(&mut self, map: &BTreeMap<K, V>) {
        let mut inner = Encoder::new();
        inner.raw(&(map.len() as u64).to_le_bytes());
        for (key, value) in map {
            inner.field(key);
            inner.canonical(value);
        }
        self.frame(&inner.bytes);
    }

    /// Raw bytes inside a field payload. Public for [`Field`] impls in other crates; it writes no frame.
    pub fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn frame(&mut self, payload: &[u8]) {
        self.bytes
            .extend_from_slice(&(payload.len() as u64).to_le_bytes());
        self.bytes.extend_from_slice(payload);
    }

    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads canonical bytes strictly.
#[derive(Debug)]
pub struct Decoder<'a> {
    input: &'a [u8],
    position: usize,
}

impl<'a> Decoder<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Self { input, position: 0 }
    }

    /// Read one framed field.
    pub fn field<F: Field>(&mut self) -> Result<F> {
        let payload = self.frame()?;
        let mut inner = Decoder::new(payload);
        let value = F::decode_payload(&mut inner)?;
        inner.finish()?;
        Ok(value)
    }

    /// Read a nested canonical value written by [`Encoder::canonical`].
    pub fn canonical<T: Canonical>(&mut self) -> Result<T> {
        decode(self.frame()?)
    }

    /// Read a sequence written by [`Encoder::canonical_seq`].
    pub fn canonical_seq<T: Canonical>(&mut self) -> Result<Vec<T>> {
        let payload = self.frame()?;
        let mut inner = Decoder::new(payload);
        let count = inner.count(8)?;
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(inner.canonical()?);
        }
        inner.finish()?;
        Ok(values)
    }

    /// Read a map written by [`Encoder::canonical_map`], refusing keys that are not strictly ascending.
    pub fn canonical_map<K: Field + Ord, V: Canonical>(&mut self) -> Result<BTreeMap<K, V>> {
        let payload = self.frame()?;
        let mut inner = Decoder::new(payload);
        let count = inner.count(16)?;
        let mut map = BTreeMap::new();
        for _ in 0..count {
            let key: K = inner.field()?;
            if map.last_key_value().is_some_and(|(last, _)| *last >= key) {
                return Err(malformed("map keys are not in strictly ascending order"));
            }
            let value = inner.canonical()?;
            map.insert(key, value);
        }
        inner.finish()?;
        Ok(map)
    }

    /// Exactly `N` raw bytes of the current payload. Public for [`Field`] impls in other crates.
    pub fn raw<const N: usize>(&mut self) -> Result<[u8; N]> {
        let end = self
            .position
            .checked_add(N)
            .filter(|end| *end <= self.input.len())
            .ok_or_else(|| malformed("payload is shorter than its type requires"))?;
        let mut out = [0u8; N];
        out.copy_from_slice(&self.input[self.position..end]);
        self.position = end;
        Ok(out)
    }

    /// All remaining payload bytes.
    pub fn rest(&mut self) -> &'a [u8] {
        let rest = &self.input[self.position..];
        self.position = self.input.len();
        rest
    }

    /// An element count, bounded by the bytes left: each element takes at least `min_bytes`, so a forged count can
    /// never drive an allocation larger than the input.
    pub fn count(&mut self, min_bytes: usize) -> Result<usize> {
        let count = u64::from_le_bytes(self.raw::<8>()?);
        let remaining = (self.input.len() - self.position) as u64;
        if count > remaining / min_bytes.max(1) as u64 {
            return Err(malformed("element count exceeds the bytes that remain"));
        }
        Ok(count as usize)
    }

    /// Refuse trailing bytes.
    pub fn finish(&self) -> Result<()> {
        if self.position == self.input.len() {
            Ok(())
        } else {
            Err(malformed("trailing bytes after the last field"))
        }
    }

    fn frame(&mut self) -> Result<&'a [u8]> {
        let length = u64::from_le_bytes(self.raw::<8>()?);
        let length = usize::try_from(length)
            .ok()
            .filter(|length| *length <= self.input.len() - self.position)
            .ok_or_else(|| malformed("field length exceeds the bytes that remain"))?;
        let payload = &self.input[self.position..self.position + length];
        self.position += length;
        Ok(payload)
    }
}

/// A primitive field type with exactly one payload encoding.
pub trait Field {
    fn encode_payload(&self, encoder: &mut Encoder);
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self>
    where
        Self: Sized;
}

impl Field for bool {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&[u8::from(*self)]);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        match decoder.raw::<1>()? {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(malformed("a boolean payload is neither 0 nor 1")),
        }
    }
}

macro_rules! fixed_le {
    ($($t:ty),*) => {$(
        impl Field for $t {
            fn encode_payload(&self, encoder: &mut Encoder) {
                encoder.raw(&self.to_le_bytes());
            }
            fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
                Ok(<$t>::from_le_bytes(decoder.raw()?))
            }
        }
    )*};
}
fixed_le!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

impl Field for String {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        std::str::from_utf8(decoder.rest())
            .map(str::to_owned)
            .map_err(|_| malformed("a string payload is not UTF-8"))
    }
}

/// A reduced rational: numerator `i128` LE, then the strictly positive denominator as `u128` LE.
impl Field for Rational {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.numerator().to_le_bytes());
        encoder.raw(&(self.denominator() as u128).to_le_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let numerator = i128::from_le_bytes(decoder.raw()?);
        let denominator = u128::from_le_bytes(decoder.raw()?);
        let denominator = i128::try_from(denominator)
            .ok()
            .filter(|d| *d > 0)
            .ok_or_else(|| malformed("a rational denominator is zero or out of range"))?;
        let value = Rational::new(numerator, denominator)?;
        if value.numerator() != numerator || value.denominator() != denominator {
            return Err(malformed("a rational is not in lowest terms"));
        }
        Ok(value)
    }
}

impl Field for SourceF64 {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.to_bits().to_le_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        SourceF64::new(f64::from_bits(u64::from_le_bytes(decoder.raw()?)))
    }
}

/// An element as its atomic number byte.
impl Field for Element {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&[self.atomic_number()]);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Element::from_atomic_number(decoder.raw::<1>()?[0])
    }
}

/// `None` is the one-byte payload `0`; `Some(v)` is `1` followed by the framed field `v`.
impl<T: Field> Field for Option<T> {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            None => encoder.raw(&[0]),
            Some(value) => {
                encoder.raw(&[1]);
                encoder.field(value);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        match decoder.raw::<1>()? {
            [0] => Ok(None),
            [1] => Ok(Some(decoder.field()?)),
            _ => Err(malformed("an option tag is neither 0 nor 1")),
        }
    }
}

/// An ordered sequence: `u64` LE count, then one framed field per item. Order is significant.
impl<T: Field> Field for Vec<T> {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&(self.len() as u64).to_le_bytes());
        for item in self {
            encoder.field(item);
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let count = decoder.count(8)?;
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(decoder.field()?);
        }
        Ok(items)
    }
}

/// A map in `BTreeMap` key order: `u64` LE count, then framed key and framed value per entry. Decoding refuses keys
/// that are not strictly ascending, so a map has exactly one encoding whatever its insertion order.
impl<K: Field + Ord, V: Field> Field for BTreeMap<K, V> {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&(self.len() as u64).to_le_bytes());
        for (key, value) in self {
            encoder.field(key);
            encoder.field(value);
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let count = decoder.count(16)?;
        let mut map = BTreeMap::new();
        for _ in 0..count {
            let key: K = decoder.field()?;
            if map.last_key_value().is_some_and(|(last, _)| *last >= key) {
                return Err(malformed("map keys are not in strictly ascending order"));
            }
            let value = decoder.field()?;
            map.insert(key, value);
        }
        Ok(map)
    }
}

/// The refusal for bytes the encoder could not have produced. Downstream `Canonical` impls use it for their own
/// validity checks (for example a decoded count that must be positive), so every malformed encoding refuses alike.
pub fn malformed(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        format!("malformed canonical encoding: {reason}"),
        "Supply bytes produced by the §30.1 encoder for this kind and version; never repair or re-order them by hand.",
    )
}
