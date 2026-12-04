//! `Id<K>`: the content identity every FrankenChemistry identity type is built on (§30.1, §43.1; BD-032.05).
//!
//! An id is the full 32-byte BLAKE3 domain hash of a value's canonical fields, with the domain tag
//! `org.franken-chemistry.<kind>.v<n>` as the BLAKE3 key-derivation context. Display form `fchem:<kind>:<hex64>`;
//! pack-safe form `fchem.<kind>.<hex64>` (`:` is not an xtask identifier byte). Lineage keeps all 32 bytes
//! (INV-ID-09): [`Id::short`] prints a truncated form for humans, and nothing parses or accepts one. There is no
//! `From<[u8; 8]>` and no constructor from fewer than 32 bytes (CGX-04, PD-47).
//!
//! ```
//! use fchem_elements::codec::{Id, IdKind};
//! struct Probe;
//! impl IdKind for Probe { const KIND: &'static str = "probe"; }
//! let full: Id<Probe> = Id::from_full_bytes([7u8; 32]);
//! assert_eq!(full.as_bytes(), &[7u8; 32]);
//! ```
//!
//! The same program with an 8-byte prefix does not compile, because no such constructor exists:
//!
//! ```compile_fail
//! use fchem_elements::codec::{Id, IdKind};
//! struct Probe;
//! impl IdKind for Probe { const KIND: &'static str = "probe"; }
//! let prefix: Id<Probe> = Id::from([7u8; 8]);
//! ```

use super::{Canonical, domain_tag_for, encode_fields, malformed};
use crate::Result;
use fs_blake3::{ContentHash, hash_domain};
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// An identity kind: the `<kind>` of the domain tag and of the display and pack-safe forms.
///
/// `KIND` must satisfy [`is_valid_kind`]; an `Id<K>` with an invalid kind fails to compile where it is used.
pub trait IdKind {
    const KIND: &'static str;
}

/// 1 to 57 bytes of `[a-z0-9-]`, starting with a letter: the pack-safe form then fits the 128-byte xtask identifier
/// cap (6 + 57 + 1 + 64 = 128) and the `:`/`.` separators stay unambiguous.
pub const fn is_valid_kind(kind: &str) -> bool {
    let bytes = kind.as_bytes();
    if bytes.is_empty() || bytes.len() > 57 || !bytes[0].is_ascii_lowercase() {
        return false;
    }
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if !(byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
            return false;
        }
        index += 1;
    }
    true
}

/// A full 32-byte content identity of kind `K`.
pub struct Id<K: IdKind>(ContentHash, PhantomData<fn() -> K>);

impl<K: IdKind> Id<K> {
    const KIND_IS_VALID: () = assert!(
        is_valid_kind(K::KIND),
        "IdKind::KIND must be 1-57 bytes of [a-z0-9-] starting with a letter"
    );

    /// The identity of `value`: BLAKE3 over its framed canonical fields, keyed by its domain tag.
    pub fn of<T: Canonical<Kind = K>>(value: &T) -> Self {
        let () = Self::KIND_IS_VALID;
        Self(
            hash_domain(&domain_tag_for(value), &encode_fields(value)),
            PhantomData,
        )
    }

    /// Rebuild an id read back from lineage storage. All 32 bytes are required; there is no shorter constructor.
    pub fn from_full_bytes(bytes: [u8; 32]) -> Self {
        let () = Self::KIND_IS_VALID;
        Self(ContentHash(bytes), PhantomData)
    }

    /// Parse the display form `fchem:<kind>:<hex64>`. Anything else refuses, including a truncated digest.
    pub fn from_display(text: &str) -> Result<Self> {
        Self::parse_form(text, ':')
    }

    /// Parse the pack-safe form `fchem.<kind>.<hex64>`. Anything else refuses, including a truncated digest.
    pub fn from_pack_safe(text: &str) -> Result<Self> {
        Self::parse_form(text, '.')
    }

    fn parse_form(text: &str, separator: char) -> Result<Self> {
        let () = Self::KIND_IS_VALID;
        let prefix = format!("fchem{separator}{}{separator}", K::KIND);
        let hex = text.strip_prefix(&prefix).ok_or_else(|| {
            malformed(&format!("identity {text:?} does not start with {prefix:?}"))
        })?;
        if hex.len() != 64 {
            return Err(malformed(&format!(
                "identity {text:?} carries {} hex digits; lineage, joins, cache keys and seals take all 64 (INV-ID-09)",
                hex.len()
            )));
        }
        if !hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(malformed(&format!(
                "identity {text:?} is not lowercase hexadecimal"
            )));
        }
        ContentHash::from_hex(hex)
            .map(|hash| Self(hash, PhantomData))
            .ok_or_else(|| malformed("identity digest is not hexadecimal"))
    }

    pub const fn content_hash(&self) -> ContentHash {
        self.0
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0.0
    }

    pub fn kind(&self) -> &'static str {
        K::KIND
    }

    /// `fchem:<kind>:<hex64>`.
    pub fn display(&self) -> String {
        format!("fchem:{}:{}", K::KIND, self.0.to_hex())
    }

    /// `fchem.<kind>.<hex64>`, an xtask identifier (letters, digits, `.`, `-`, `_`; at most 128 bytes).
    pub fn pack_safe(&self) -> String {
        format!("fchem.{}.{}", K::KIND, self.0.to_hex())
    }

    /// A truncated form for humans only: `fchem:<kind>:<first 12 hex>…`. Nothing parses it back (INV-ID-09).
    pub fn short(&self) -> String {
        format!("fchem:{}:{}…", K::KIND, &self.0.to_hex()[..12])
    }
}

impl<K: IdKind> Clone for Id<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K: IdKind> Copy for Id<K> {}

impl<K: IdKind> PartialEq for Id<K> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<K: IdKind> Eq for Id<K> {}

impl<K: IdKind> PartialOrd for Id<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: IdKind> Ord for Id<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<K: IdKind> Hash for Id<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<K: IdKind> fmt::Display for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

impl<K: IdKind> fmt::Debug for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

/// An id is a field like any other: its 32 bytes.
impl<K: IdKind> super::Field for Id<K> {
    fn encode_payload(&self, encoder: &mut super::Encoder) {
        encoder.raw(self.as_bytes());
    }
    fn decode_payload(decoder: &mut super::Decoder<'_>) -> Result<Self> {
        Ok(Self::from_full_bytes(decoder.raw::<32>()?))
    }
}
