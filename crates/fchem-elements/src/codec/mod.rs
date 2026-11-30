//! Bounded canonical records and full-width content identities (§30.1).
//!
//! Every value has a type tag, a little-endian `u64` payload length and a
//! payload. Records also name their schema; sequences retain their order;
//! string-keyed maps use `BTreeMap` order. Owners must encode all semantic
//! fields, including units and explicit unknowns, under a versioned schema.
//! This codec identifies encoded records, not physical specimens or truth.

mod id;

pub use id::{Id, IdKind};

use crate::{Rational, Refusal, RefusalCode, Result};
use std::collections::BTreeMap;

pub const MAX_CANONICAL_BYTES: usize = 1024 * 1024;
pub const MAX_CANONICAL_DEPTH: usize = 64;
pub const MAX_CANONICAL_FIELDS: usize = 65_536;

const BYTES: u8 = 1;
const TEXT: u8 = 2;
const U64: u8 = 3;
const I128: u8 = 4;
const RATIONAL: u8 = 5;
const F64: u8 = 6;
const BOOL: u8 = 7;
const SEQUENCE: u8 = 8;
const RECORD: u8 = 9;
const MAP: u8 = 10;

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Supply one bounded canonical value with typed, length-framed fields, a named schema, and full identities; do not repair or truncate the bytes.",
    )
}

/// Encode exactly one canonical value. A compound type normally emits one
/// named [`Encoder::record`], with its fields in the schema's declared order.
pub trait Canonical {
    fn encode(&self, encoder: &mut Encoder) -> Result<()>;
}

/// A bounded encoder. Failed writes leave the previously encoded values
/// untouched, including failures inside a compound value.
#[derive(Default)]
pub struct Encoder {
    bytes: Vec<u8>,
    depth: usize,
    fields: usize,
    roots: usize,
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    fn append(&mut self, tag: u8, payload: &[u8], descendants: usize) -> Result<()> {
        let added = payload
            .len()
            .checked_add(9)
            .ok_or_else(|| invalid("canonical length overflow"))?;
        let length = self
            .bytes
            .len()
            .checked_add(added)
            .ok_or_else(|| invalid("canonical length overflow"))?;
        let fields = self
            .fields
            .checked_add(descendants)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| invalid("canonical field count overflow"))?;
        if length > MAX_CANONICAL_BYTES || fields > MAX_CANONICAL_FIELDS {
            return Err(invalid("canonical record exceeds its byte or field limit"));
        }
        self.bytes.push(tag);
        self.bytes
            .extend_from_slice(&(payload.len() as u64).to_le_bytes());
        self.bytes.extend_from_slice(payload);
        self.fields = fields;
        self.roots += 1;
        Ok(())
    }

    fn nested(&mut self, tag: u8, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        if self.depth >= MAX_CANONICAL_DEPTH {
            return Err(invalid("canonical record exceeds its nesting limit"));
        }
        let mut child = Self {
            depth: self.depth + 1,
            ..Self::default()
        };
        f(&mut child)?;
        self.append(tag, &child.bytes, child.fields)
    }

    pub fn bytes(&mut self, value: &[u8]) -> Result<()> {
        self.append(BYTES, value, 0)
    }

    pub fn text(&mut self, value: &str) -> Result<()> {
        self.append(TEXT, value.as_bytes(), 0)
    }

    pub fn u64(&mut self, value: u64) -> Result<()> {
        self.append(U64, &value.to_le_bytes(), 0)
    }

    pub fn i128(&mut self, value: i128) -> Result<()> {
        self.append(I128, &value.to_le_bytes(), 0)
    }

    pub fn rational(&mut self, value: Rational) -> Result<()> {
        let mut payload = [0; 32];
        payload[..16].copy_from_slice(&value.numerator().to_le_bytes());
        // The current Rational deliberately bounds its positive denominator
        // to i128::MAX. The wire magnitude has the §30.1 u128 representation.
        payload[16..].copy_from_slice(&(value.denominator() as u128).to_le_bytes());
        self.append(RATIONAL, &payload, 0)
    }

    /// Preserve a finite source literal's exact bits, including negative zero.
    /// A finite encoding does not establish measurement uncertainty or units.
    pub fn f64(&mut self, value: f64) -> Result<()> {
        if !value.is_finite() {
            return Err(Refusal::new(
                RefusalCode::NonFinite,
                "canonical source literal is NaN or infinite",
                "Supply a finite sourced value or encode the missing/unknown state explicitly in its record schema.",
            ));
        }
        self.append(F64, &value.to_bits().to_le_bytes(), 0)
    }

    pub fn boolean(&mut self, value: bool) -> Result<()> {
        self.append(BOOL, &[u8::from(value)], 0)
    }

    /// An ordered sequence. Permutation is semantic; owners sort only fields
    /// whose declared schema actually makes order immaterial.
    pub fn sequence(&mut self, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        self.nested(SEQUENCE, f)
    }

    /// A schema-tagged record. The schema is itself a framed text field.
    pub fn record(&mut self, schema: &str, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        validate_schema(schema)?;
        self.nested(RECORD, |encoder| {
            encoder.text(schema)?;
            f(encoder)
        })
    }

    pub fn map<T: Canonical>(&mut self, values: &BTreeMap<String, T>) -> Result<()> {
        self.nested(MAP, |encoder| {
            for (key, value) in values {
                encoder.text(key)?;
                encoder.value(value)?;
            }
            Ok(())
        })
    }

    /// Encode one value transactionally, refusing a broken implementation that
    /// emits zero or multiple values. This wrapper adds no framing of its own.
    pub fn value<T: Canonical + ?Sized>(&mut self, value: &T) -> Result<()> {
        let mut child = Self {
            depth: self.depth,
            ..Self::default()
        };
        value.encode(&mut child)?;
        if child.roots != 1 {
            return Err(invalid(
                "a Canonical implementation must emit exactly one value",
            ));
        }
        let length = self
            .bytes
            .len()
            .checked_add(child.bytes.len())
            .ok_or_else(|| invalid("canonical length overflow"))?;
        let fields = self
            .fields
            .checked_add(child.fields)
            .ok_or_else(|| invalid("canonical field count overflow"))?;
        if length > MAX_CANONICAL_BYTES || fields > MAX_CANONICAL_FIELDS {
            return Err(invalid("canonical record exceeds its byte or field limit"));
        }
        self.bytes.extend_from_slice(&child.bytes);
        self.fields = fields;
        self.roots += 1;
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<u8>> {
        if self.roots != 1 {
            return Err(invalid(
                "canonical encoding must contain exactly one root value",
            ));
        }
        Ok(self.bytes)
    }
}

fn validate_schema(schema: &str) -> Result<()> {
    if schema.is_empty()
        || schema.len() > 128
        || !schema
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err(invalid(
            "canonical record schema must be 1–128 ASCII letters, digits, dots, hyphens or underscores",
        ));
    }
    Ok(())
}

pub fn canonical_bytes<T: Canonical + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let mut encoder = Encoder::new();
    encoder.value(value)?;
    encoder.finish()
}

/// Lossless decoded canonical values. `FloatBits` keeps signed zero distinct;
/// non-finite bit patterns refuse on encoding and decoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Bytes(Vec<u8>),
    Text(String),
    Unsigned(u64),
    Integer(i128),
    Rational(Rational),
    FloatBits(u64),
    Boolean(bool),
    Sequence(Vec<Value>),
    Record { schema: String, fields: Vec<Value> },
    Map(BTreeMap<String, Value>),
}

impl Canonical for Value {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        match self {
            Self::Bytes(value) => encoder.bytes(value),
            Self::Text(value) => encoder.text(value),
            Self::Unsigned(value) => encoder.u64(*value),
            Self::Integer(value) => encoder.i128(*value),
            Self::Rational(value) => encoder.rational(*value),
            Self::FloatBits(value) => encoder.f64(f64::from_bits(*value)),
            Self::Boolean(value) => encoder.boolean(*value),
            Self::Sequence(values) => encoder.sequence(|e| encode_values(values, e)),
            Self::Record { schema, fields } => encoder.record(schema, |e| encode_values(fields, e)),
            Self::Map(values) => encoder.map(values),
        }
    }
}

fn encode_values(values: &[Value], encoder: &mut Encoder) -> Result<()> {
    for value in values {
        encoder.value(value)?;
    }
    Ok(())
}

/// Decode exactly one canonical value. Noncanonical rational representations,
/// unordered/duplicate map keys, unknown tags and trailing bytes all refuse.
pub fn decode(bytes: &[u8]) -> Result<Value> {
    if bytes.len() > MAX_CANONICAL_BYTES {
        return Err(invalid("canonical input exceeds its byte limit"));
    }
    let mut remaining = bytes;
    let mut fields = 0;
    let value = decode_one(&mut remaining, 0, &mut fields)?;
    if !remaining.is_empty() {
        return Err(invalid("trailing bytes after the canonical root value"));
    }
    Ok(value)
}

fn fixed<const N: usize>(bytes: &[u8]) -> Result<[u8; N]> {
    bytes
        .try_into()
        .map_err(|_| invalid("canonical scalar has the wrong payload length"))
}

fn decode_one(remaining: &mut &[u8], depth: usize, fields: &mut usize) -> Result<Value> {
    if depth > MAX_CANONICAL_DEPTH || *fields >= MAX_CANONICAL_FIELDS {
        return Err(invalid(
            "canonical input exceeds its nesting or field limit",
        ));
    }
    *fields += 1;
    if remaining.len() < 9 {
        return Err(invalid("truncated canonical field header"));
    }
    let tag = remaining[0];
    let length = usize::try_from(u64::from_le_bytes(fixed(&remaining[1..9])?))
        .map_err(|_| invalid("canonical field length cannot be represented"))?;
    let end = 9usize
        .checked_add(length)
        .filter(|end| *end <= remaining.len())
        .ok_or_else(|| invalid("truncated or overflowing canonical field length"))?;
    let payload = &remaining[9..end];
    *remaining = &remaining[end..];
    Ok(match tag {
        BYTES => Value::Bytes(payload.to_vec()),
        TEXT => Value::Text(
            std::str::from_utf8(payload)
                .map_err(|_| invalid("canonical text is not UTF-8"))?
                .to_owned(),
        ),
        U64 => Value::Unsigned(u64::from_le_bytes(fixed(payload)?)),
        I128 => Value::Integer(i128::from_le_bytes(fixed(payload)?)),
        RATIONAL => {
            let bytes: [u8; 32] = fixed(payload)?;
            let n = i128::from_le_bytes(fixed(&bytes[..16])?);
            let d = i128::try_from(u128::from_le_bytes(fixed(&bytes[16..])?)).map_err(|_| {
                invalid("canonical rational denominator exceeds its supported representation")
            })?;
            let value = Rational::new(n, d)?;
            if value.numerator() != n || value.denominator() != d {
                return Err(invalid(
                    "canonical rational is not reduced with a positive denominator",
                ));
            }
            Value::Rational(value)
        }
        F64 => {
            let bits = u64::from_le_bytes(fixed(payload)?);
            if !f64::from_bits(bits).is_finite() {
                return Err(Refusal::new(
                    RefusalCode::NonFinite,
                    "canonical source literal is NaN or infinite",
                    "Supply a finite sourced literal or an explicitly encoded unknown state.",
                ));
            }
            Value::FloatBits(bits)
        }
        BOOL => match payload {
            [0] => Value::Boolean(false),
            [1] => Value::Boolean(true),
            _ => return Err(invalid("canonical boolean must be one byte, zero or one")),
        },
        SEQUENCE | RECORD | MAP => {
            let mut nested = payload;
            if depth >= MAX_CANONICAL_DEPTH {
                return Err(invalid("canonical input exceeds its nesting limit"));
            }
            if tag == MAP {
                let mut values = BTreeMap::new();
                while !nested.is_empty() {
                    let Value::Text(key) = decode_one(&mut nested, depth + 1, fields)? else {
                        return Err(invalid("canonical map key must be text"));
                    };
                    if values
                        .last_key_value()
                        .is_some_and(|(previous, _)| previous >= &key)
                    {
                        return Err(invalid(
                            "canonical map keys must be unique and strictly ordered",
                        ));
                    }
                    let value = decode_one(&mut nested, depth + 1, fields)?;
                    values.insert(key, value);
                }
                Value::Map(values)
            } else {
                let schema = if tag == RECORD {
                    let Value::Text(schema) = decode_one(&mut nested, depth + 1, fields)? else {
                        return Err(invalid("canonical record must begin with its text schema"));
                    };
                    validate_schema(&schema)?;
                    Some(schema)
                } else {
                    None
                };
                let mut values = Vec::new();
                while !nested.is_empty() {
                    values.push(decode_one(&mut nested, depth + 1, fields)?);
                }
                match schema {
                    Some(schema) => Value::Record {
                        schema,
                        fields: values,
                    },
                    None => Value::Sequence(values),
                }
            }
        }
        _ => return Err(invalid("unknown canonical value tag")),
    })
}

macro_rules! leaf {
    ($ty:ty, $method:ident) => {
        impl Canonical for $ty {
            fn encode(&self, encoder: &mut Encoder) -> Result<()> {
                encoder.$method(*self)
            }
        }
    };
}
leaf!(u64, u64);
leaf!(i128, i128);
leaf!(Rational, rational);
leaf!(f64, f64);
leaf!(bool, boolean);

impl Canonical for str {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.text(self)
    }
}
impl Canonical for String {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.text(self)
    }
}
impl Canonical for [u8] {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.bytes(self)
    }
}
impl<const N: usize> Canonical for [u8; N] {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.bytes(self)
    }
}
impl<T: Canonical> Canonical for Vec<T> {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.sequence(|e| {
            for value in self {
                e.value(value)?;
            }
            Ok(())
        })
    }
}
impl<T: Canonical> Canonical for BTreeMap<String, T> {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.map(self)
    }
}
