//! The §30.1 length-framed canonical encoding, kept crate-private.
//!
//! Every field is a key and a value, each preceded by its byte count as a little-endian
//! `u64`; keys are emitted in `BTreeMap` order. This private copy exists until the shared
//! encoder in `fchem-elements` (BD-032.04/.05) is adopted; switching to it must give the
//! same bytes for the same fields, which the byte-level framing tests below pin.

use std::collections::BTreeMap;

pub(crate) fn frame_fields(fields: &BTreeMap<&'static str, Vec<u8>>) -> Vec<u8> {
    let total: usize = fields.iter().map(|(k, v)| 16 + k.len() + v.len()).sum();
    let mut out = Vec::with_capacity(total);
    for (key, value) in fields {
        out.extend_from_slice(&(key.len() as u64).to_le_bytes());
        out.extend_from_slice(key.as_bytes());
        out.extend_from_slice(&(value.len() as u64).to_le_bytes());
        out.extend_from_slice(value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framing_is_length_prefixed_and_key_ordered() {
        let mut fields = BTreeMap::new();
        fields.insert("b", vec![2u8]);
        fields.insert("a", vec![1u8, 1]);
        let bytes = frame_fields(&fields);
        let mut expected = Vec::new();
        expected.extend_from_slice(&1u64.to_le_bytes());
        expected.push(b'a');
        expected.extend_from_slice(&2u64.to_le_bytes());
        expected.extend_from_slice(&[1, 1]);
        expected.extend_from_slice(&1u64.to_le_bytes());
        expected.push(b'b');
        expected.extend_from_slice(&1u64.to_le_bytes());
        expected.push(2);
        assert_eq!(bytes, expected);
    }

    #[test]
    fn framing_separates_field_boundaries() {
        // Without length framing "ab"+"c" and "a"+"bc" would collide.
        let mut one = BTreeMap::new();
        one.insert("k", b"ab".to_vec());
        one.insert("l", b"c".to_vec());
        let mut two = BTreeMap::new();
        two.insert("k", b"a".to_vec());
        two.insert("l", b"bc".to_vec());
        assert_ne!(frame_fields(&one), frame_fields(&two));
    }
}
