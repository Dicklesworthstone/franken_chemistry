//! The content-addressed record store over the §30.1 encoding (BD-043.01; INV-ID-09).
//!
//! A record is any [`Canonical`] value. The store keeps its complete canonical encoding (domain tag
//! `org.franken-chemistry.<kind>.v<n>`, `u64` LE framing, `BTreeMap` key order, exact rationals, `f64` bits; the codec
//! is `fchem-elements`') under its full 32-byte [`Id<K>`]. The key type is private and is built only from an `Id<K>`,
//! which has no constructor from fewer than 32 bytes, so no lookup, join or seal here can run on a prefix. A printed
//! short form ([`Id::short`]) parses nowhere; the text lookups accept only the 64-hex display and pack-safe forms.
//!
//! Records are identity, never property claims: a digest says which bytes were encoded, not that a material is
//! completely known (§30.7; INV-ID-90). Two distinct encodings under one id are a Sev-0 [`Collision`] (§13 table).
//!
//! The property-key registry lives with the records (BD-055.01): [`keys`] holds §8.2's method-keyed Tg family and the
//! legacy key with their mandatory axes, and [`rekey`] the `rekey.v1` mapping record of the lossless `seed-v1` re-key
//! (BD-055.02).

pub mod chemreg;
pub mod keys;
pub mod rekey;

use crate::refusal::{Collision, Error, Refusal, RefusalCode, Result};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fs_blake3::{ContentHash, hash_bytes, hash_domain};
use std::collections::BTreeMap;

/// Domain tag of the store seal (§30.1 form).
pub const SEAL_DOMAIN: &str = "org.franken-chemistry.registry-seal.v1";

/// The full-width store key: the identity kind and all 32 bytes. Private and built only from an [`Id<K>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StoreKey {
    kind: &'static str,
    bytes: [u8; 32],
}

impl StoreKey {
    fn of<K: IdKind>(id: &Id<K>) -> Self {
        Self {
            kind: K::KIND,
            bytes: *id.as_bytes(),
        }
    }
}

/// The seal of a store: one BLAKE3 over every `(kind, full id, BLAKE3 of the encoding)` in key order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StoreSeal(ContentHash);

impl StoreSeal {
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0.0
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex()
    }
}

/// An in-memory content-addressed store. Every key is a full 32-byte identity.
#[derive(Clone, Debug, Default)]
pub struct RecordStore {
    records: BTreeMap<StoreKey, Vec<u8>>,
    spellings: BTreeMap<String, Id<UpstreamKeyKind>>,
}

impl RecordStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `value` under `Id::of(value)` and return the id. Storing the same encoding again is a no-op; a different
    /// encoding under an id already held is a Sev-0 [`Collision`] and leaves the store unchanged.
    pub fn insert<T: Canonical>(&mut self, value: &T) -> Result<Id<T::Kind>> {
        let id = Id::of(value);
        let bytes = codec::encode(value);
        let key = StoreKey::of(&id);
        match self.records.get(&key) {
            Some(stored) if *stored == bytes => Ok(id),
            Some(stored) => Err(Error::Collision(Collision {
                id: id.display(),
                stored_blake3: hash_bytes(stored).to_hex(),
                offered_blake3: hash_bytes(&bytes).to_hex(),
            })),
            None => {
                self.records.insert(key, bytes);
                Ok(id)
            }
        }
    }

    /// The record under `id`, decoded. The decoded value is re-hashed; a mismatch is a Sev-0 [`Collision`].
    pub fn get<T: Canonical>(&self, id: &Id<T::Kind>) -> Result<Option<T>> {
        let Some(bytes) = self.records.get(&StoreKey::of(id)) else {
            return Ok(None);
        };
        let value: T = codec::decode(bytes)?;
        let rehashed = Id::of(&value);
        if rehashed != *id {
            return Err(Error::Collision(Collision {
                id: id.display(),
                stored_blake3: hash_bytes(bytes).to_hex(),
                offered_blake3: rehashed.display(),
            }));
        }
        Ok(Some(value))
    }

    /// The stored canonical encoding under `id`.
    pub fn encoding<K: IdKind>(&self, id: &Id<K>) -> Option<&[u8]> {
        self.records.get(&StoreKey::of(id)).map(Vec::as_slice)
    }

    pub fn contains<K: IdKind>(&self, id: &Id<K>) -> bool {
        self.records.contains_key(&StoreKey::of(id))
    }

    /// Look a record up by its display (`fchem:<kind>:<hex64>`) or pack-safe (`fchem.<kind>.<hex64>`) text. Any other
    /// text refuses, a truncated digest included (INV-ID-09).
    pub fn lookup_text<K: IdKind>(&self, text: &str) -> Result<Option<&[u8]>> {
        let id = Id::<K>::from_display(text).or_else(|_| Id::<K>::from_pack_safe(text))?;
        Ok(self.encoding(&id))
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The store seal over every full key and the BLAKE3 of every encoding, in key order.
    pub fn seal(&self) -> StoreSeal {
        let mut encoder = Encoder::new();
        for (key, bytes) in &self.records {
            encoder.str_field(key.kind);
            encoder.raw(&key.bytes);
            encoder.raw(&hash_bytes(bytes).0);
        }
        StoreSeal(hash_domain(SEAL_DOMAIN, &encoder.finish()))
    }

    /// Record a reused upstream key under both its source spelling and its compiled name (§30.7 rule 6). Either
    /// spelling then resolves to the one record. A spelling already bound to a different record refuses
    /// `FCHEM-ID-SOURCE-AMBIGUOUS` and changes nothing.
    pub fn record_upstream_key(
        &mut self,
        source: &str,
        compiled: &str,
    ) -> Result<Id<UpstreamKeyKind>> {
        let key = UpstreamKey::new(source, compiled)?;
        let id = Id::of(&key);
        for spelling in [source, compiled] {
            if let Some(bound) = self.spellings.get(spelling)
                && *bound != id
            {
                return Err(Refusal::new(
                    RefusalCode::SourceAmbiguous,
                    format!("upstream key spelling {spelling:?} already names {bound}, not {id}"),
                    "Name the manifest version whose compiled name applies, or record the key under one spelling pair.",
                )
                .into());
            }
        }
        self.insert(&key)?;
        self.spellings.insert(source.to_owned(), id);
        self.spellings.insert(compiled.to_owned(), id);
        Ok(id)
    }

    /// The upstream key record either of its spellings names.
    pub fn resolve_upstream_key(
        &self,
        spelling: &str,
    ) -> Result<Option<(Id<UpstreamKeyKind>, UpstreamKey)>> {
        let Some(id) = self.spellings.get(spelling) else {
            return Ok(None);
        };
        Ok(self.get(id)?.map(|key| (*id, key)))
    }
}

/// Inner join of two keyed lists on the full 32-byte id, in `left` order. Ids that share any prefix but differ in any
/// byte never join (G-ID-05; INV-ID-09).
pub fn join_on_id<'a, K: IdKind, L, R>(
    left: &'a [(Id<K>, L)],
    right: &'a [(Id<K>, R)],
) -> Vec<(Id<K>, &'a L, &'a R)> {
    let mut index: BTreeMap<Id<K>, Vec<&'a R>> = BTreeMap::new();
    for (id, value) in right {
        index.entry(*id).or_default().push(value);
    }
    let mut joined = Vec::new();
    for (id, value) in left {
        for matched in index.get(id).into_iter().flatten() {
            joined.push((*id, value, *matched));
        }
    }
    joined
}

/// Identity kind of an upstream key record.
#[derive(Debug)]
pub enum UpstreamKeyKind {}

impl IdKind for UpstreamKeyKind {
    const KIND: &'static str = "upstream-key";
}

/// A reused upstream property key with both spellings (§30.4 rule 6): the source spelling (`seed-v1`'s
/// `glass_transition_temperature`) and the compiled name (`glass-transition-temperature`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpstreamKey {
    source: String,
    compiled: String,
}

impl UpstreamKey {
    /// Both spellings must be xtask identifiers: 1-128 bytes of ASCII letters, digits, `.`, `-` and `_` (§30.1).
    pub fn new(source: &str, compiled: &str) -> std::result::Result<Self, Refusal> {
        for (name, value) in [("source", source), ("compiled", compiled)] {
            let valid = (1..=128).contains(&value.len())
                && value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'));
            if !valid {
                return Err(codec::malformed(&format!(
                    "upstream key {name} spelling {value:?} is not an xtask identifier (1-128 bytes of [A-Za-z0-9._-])"
                ))
                .into());
            }
        }
        Ok(Self {
            source: source.to_owned(),
            compiled: compiled.to_owned(),
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn compiled(&self) -> &str {
        &self.compiled
    }
}

impl Canonical for UpstreamKey {
    type Kind = UpstreamKeyKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.source);
        encoder.str_field(&self.compiled);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let source: String = decoder.field()?;
        let compiled: String = decoder.field()?;
        Self::new(&source, &compiled).map_err(|refusal| codec::malformed(&refusal.reason))
    }
}

#[cfg(test)]
mod tests {
    //! Planted Sev-0 collisions. A real one needs a BLAKE3 collision, so the planted arm writes other bytes under an
    //! id directly. Green proves the store refuses to overwrite or to serve them; it does not prove BLAKE3 sound.
    use super::*;

    fn planted(store: &mut RecordStore, id: &Id<UpstreamKeyKind>, bytes: Vec<u8>) {
        store.records.insert(StoreKey::of(id), bytes);
    }

    #[test]
    fn insert_over_distinct_bytes_under_one_id_is_a_sev0_collision() {
        let key = UpstreamKey::new("source_name", "compiled-name").unwrap();
        let other = UpstreamKey::new("other_name", "other-name").unwrap();
        let id = Id::of(&key);
        let mut store = RecordStore::new();
        planted(&mut store, &id, codec::encode(&other));
        let seal = store.seal();
        let Err(Error::Collision(collision)) = store.insert(&key) else {
            panic!("distinct content under one id was accepted");
        };
        assert_eq!(collision.id, id.display());
        assert_ne!(collision.stored_blake3, collision.offered_blake3);
        assert_eq!(
            store.seal(),
            seal,
            "a collision must leave the store unchanged"
        );
        assert_eq!(store.encoding(&id), Some(codec::encode(&other).as_slice()));
    }

    #[test]
    fn get_of_bytes_that_do_not_rehash_to_their_id_is_a_sev0_collision() {
        let key = UpstreamKey::new("source_name", "compiled-name").unwrap();
        let other = UpstreamKey::new("other_name", "other-name").unwrap();
        let id = Id::of(&key);
        let mut store = RecordStore::new();
        planted(&mut store, &id, codec::encode(&other));
        assert!(matches!(
            store.get::<UpstreamKey>(&id),
            Err(Error::Collision(_))
        ));
        let mut honest = RecordStore::new();
        honest.insert(&key).unwrap();
        assert_eq!(honest.get::<UpstreamKey>(&id), Ok(Some(key)));
    }
}
