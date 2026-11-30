use super::{Canonical, Encoder, canonical_bytes, invalid};
use crate::{Refusal, Result};
use fs_blake3::{ContentHash, hash_domain};
use std::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    str::FromStr,
};

/// The owner of a record type chooses a permanent kind and encoding version.
/// Kinds are 1–32 lowercase ASCII letters/digits/hyphens, starting with a letter.
/// A version change changes the hash domain, even for identical record bytes.
pub trait IdKind {
    const KIND: &'static str;
    const VERSION: u32 = 1;
}

/// A full content identity, typed by its owning schema.
///
/// Parsing an ID identifies a referenced record; it does not prove that the
/// record is present, its bytes match, or a scientific claim is admitted.
///
/// Short digests are never accepted as keys:
/// ```compile_fail
/// use fchem_elements::codec::{Id, IdKind};
/// struct Ingredient;
/// impl IdKind for Ingredient { const KIND: &'static str = "ingredient"; }
/// let id: Id<Ingredient> = [0u8; 8].into();
/// ```
/// Different kinds cannot be substituted:
/// ```compile_fail
/// use fchem_elements::codec::{Id, IdKind};
/// struct Recipe;
/// struct Route;
/// impl IdKind for Recipe { const KIND: &'static str = "formulation"; }
/// impl IdKind for Route { const KIND: &'static str = "route"; }
/// let recipe = Id::<Recipe>::of("record").unwrap();
/// let route: Id<Route> = recipe;
/// ```
pub struct Id<K: IdKind> {
    hash: ContentHash,
    kind: PhantomData<K>,
}

fn validate_kind<K: IdKind>() -> Result<()> {
    let kind = K::KIND.as_bytes();
    if kind.is_empty()
        || kind.len() > 32
        || !kind[0].is_ascii_lowercase()
        || !kind
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        || K::VERSION == 0
    {
        return Err(invalid("identity kind or schema version is invalid"));
    }
    Ok(())
}

impl<K: IdKind> Id<K> {
    pub fn of<T: Canonical + ?Sized>(record: &T) -> Result<Self> {
        validate_kind::<K>()?;
        let bytes = canonical_bytes(record)?;
        let domain = format!("org.franken-chemistry.{}.v{}", K::KIND, K::VERSION);
        Ok(Self {
            hash: hash_domain(&domain, &bytes),
            kind: PhantomData,
        })
    }

    /// Import all 32 bytes of a referenced identity. This is not a certificate
    /// that a record with that digest exists; use `matches` on retrieved bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self> {
        validate_kind::<K>()?;
        Ok(Self {
            hash: ContentHash(bytes),
            kind: PhantomData,
        })
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        self.hash.as_bytes()
    }
    pub fn full_bytes(&self) -> [u8; 32] {
        *self.hash.as_bytes()
    }

    pub fn display(&self) -> String {
        format!("fchem:{}:{}", K::KIND, self.hash)
    }
    pub fn pack_safe(&self) -> String {
        format!("fchem.{}.{}", K::KIND, self.hash)
    }

    /// Accept only the exact display or pack-safe form and 64 lowercase hex
    /// digits. No whitespace, uppercase aliases, mixed separators or prefixes.
    pub fn parse(text: &str) -> Result<Self> {
        validate_kind::<K>()?;
        let display_prefix = format!("fchem:{}:", K::KIND);
        let pack_prefix = format!("fchem.{}.", K::KIND);
        let hex = text
            .strip_prefix(&display_prefix)
            .or_else(|| text.strip_prefix(&pack_prefix))
            .ok_or_else(|| invalid("identity does not have the expected full kind-tagged form"))?;
        if hex.len() != 64
            || !hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(invalid(
                "identity must contain exactly 64 lowercase hexadecimal digits",
            ));
        }
        let hash =
            ContentHash::from_hex(hex).ok_or_else(|| invalid("malformed full identity digest"))?;
        Ok(Self {
            hash,
            kind: PhantomData,
        })
    }

    /// Recompute the canonical digest before accepting retrieved content.
    pub fn matches<T: Canonical + ?Sized>(&self, record: &T) -> Result<bool> {
        Ok(*self == Self::of(record)?)
    }
}

impl<K: IdKind> Canonical for Id<K> {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("fchem.id.v1", |e| {
            e.text(K::KIND)?;
            e.u64(u64::from(K::VERSION))?;
            e.bytes(self.as_bytes())
        })
    }
}
impl<K: IdKind> Copy for Id<K> {}
impl<K: IdKind> Clone for Id<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: IdKind> PartialEq for Id<K> {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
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
        self.hash.cmp(&other.hash)
    }
}
impl<K: IdKind> Hash for Id<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}
impl<K: IdKind> fmt::Display for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "fchem:{}:{}", K::KIND, self.hash)
    }
}
impl<K: IdKind> fmt::Debug for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl<K: IdKind> FromStr for Id<K> {
    type Err = Refusal;
    fn from_str(text: &str) -> Result<Self> {
        Self::parse(text)
    }
}
