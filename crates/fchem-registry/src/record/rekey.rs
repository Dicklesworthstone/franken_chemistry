//! The `rekey.v1` mapping record: a content-addressed `data/chemreg` record (BD-055.02; plan §8.5, §30, §30.6, §32.4;
//! INV-ID-07; ADR-019).
//!
//! FrankenSim is read-only, so a `seed-v1` Tg row is re-keyed by a FrankenChemistry record, never by an edit upstream.
//! A record holds the §30.2 `UpstreamPackRef` triple (FrankenSim rev, pack id, compiled content hash), the claim id
//! (the `properties.tsv` scalar id), both key spellings (the source key and the manifest-compiled key, §30.4 rule 6),
//! the target key, a `method_family` (one of the five), the `*_known` axes it adds, a source label (the original key
//! name, where §30.6 keeps one) and an `anchor_eligible` flag. The source claim and its bytes are untouched, so the
//! mapping is invertible by construction (INV-ID-07); `fchem-packs` enforces it on read (§30 preamble).
//!
//! The identity is [`Id<RekeyKind>`] over the §30.1 encoding (domain `org.franken-chemistry.rekey.v1`). On disk a
//! record is its canonical text ([`Rekey::to_text`], schema line `fchem.rekey.v1`) in `data/chemreg/rekey/`, one file
//! per record named by its pack-safe content address (`fchem.rekey.<hex64>.tsv`; BD-055.03 [U] default).
//! [`load_dir`] reads that directory and rejects a file whose name is not its record's address.
//!
//! Validation against the key registry ([`Rekey::validate`]) checks that the target key is registered, that a
//! method-named target agrees with the record's `method_family`, and that `anchor_eligible` is set only on the §8.2
//! anchor key from a row whose method is stated (INV-ID-06; KILL-ID-01's anchor arm) and whose heating rate is
//! stated: an added `heating_rate_known [0,0]` leaves the midpoint without the stated rate §8.5 requires of an anchor,
//! and OPEN-ID-01 gives no default. Added axes are otherwise never checked against the target's declared axes: the
//! legacy target declares none (§8.2 "—"), so that check would refuse every §30.6 record (BD-055.02 [U]). §29.6 names
//! no code for a record-validation failure: it is [`Error::Rejected`].
//!
//! After UA-03 a record is meant to re-emit as one key plus a `ThermalTransitionTestContext` whose unknown fields keep
//! the `*_known [0,0]` values (§30.6). That upstream type does not exist yet; the record keeps every field the re-emit
//! needs, and the re-emit itself is not built here (OPEN until UA-03 lands).

use super::keys::{AnchorRole, HEATING_RATE, KNOWN_SUFFIX, KeyEntry, KeyRegistry, MethodFamily};
use crate::refusal::{Error, Result};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use std::collections::BTreeSet;
use std::path::Path;

/// The schema line of a record's text form.
pub const SCHEMA: &str = "fchem.rekey.v1";
/// The text form's value for "no source label". It is an xtask identifier, so [`Rekey::new`] refuses it as a label:
/// a record labelled `-` would write the same text as an unlabelled one.
pub const NO_LABEL: &str = "-";
/// The one added axis that is not a `*_known` axis (§30.6 row 5): `value_qualifier_approximate [1,1]` with a caveat.
pub const APPROXIMATE_AXIS: &str = "value_qualifier_approximate";

/// Identity kind of a `rekey.v1` record.
#[derive(Debug)]
pub enum RekeyKind {}

impl IdKind for RekeyKind {
    const KIND: &'static str = "rekey";
}

/// An xtask identifier (§30.1): 1–128 bytes of ASCII letters, digits, `.`, `-` and `_`.
fn is_identifier(text: &str) -> bool {
    (1..=128).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn identifier(field: &str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::rejected(format!(
            "rekey.v1 field `{field}` is missing"
        )));
    }
    if !is_identifier(value) {
        return Err(Error::rejected(format!(
            "rekey.v1 field `{field}` = {value:?} is not an xtask identifier (1-128 bytes of [A-Za-z0-9._-])"
        )));
    }
    Ok(())
}

fn hex32(bytes: &[u8; 32]) -> String {
    fs_blake3::ContentHash(*bytes).to_hex()
}

/// The next field line, which must be `<name>\t<value>`.
fn take(rows: &[Vec<&str>], at: &mut usize, name: &str) -> Result<String> {
    match rows.get(*at) {
        Some(cells) if cells.len() == 2 && cells[0] == name => {
            *at += 1;
            Ok(cells[1].to_owned())
        }
        _ => Err(Error::rejected(format!(
            "rekey.v1 field `{name}` is missing (expected at field line {})",
            *at + 1
        ))),
    }
}

fn parse_hex32(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64
        || !text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// The §30.2 `UpstreamPackRef` triple as a record carries it. The `upstream` identity kind itself is `fchem-packs`'
/// (`import::rekey::UpstreamPackRef`), which converts both ways: the dependency runs packs → registry.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackRef {
    frankensim_rev: String,
    pack_id: String,
    compiled_content_hash: [u8; 32],
}

impl PackRef {
    /// Rejects a revision that is not 40 lowercase hex digits and a pack id that is not an xtask identifier.
    pub fn new(
        frankensim_rev: &str,
        pack_id: &str,
        compiled_content_hash: [u8; 32],
    ) -> Result<Self> {
        if frankensim_rev.len() != 40
            || !frankensim_rev
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::rejected(format!(
                "rekey.v1 field `frankensim_rev` = {frankensim_rev:?} is not 40 lowercase hex digits"
            )));
        }
        identifier("pack_id", pack_id)?;
        Ok(Self {
            frankensim_rev: frankensim_rev.to_owned(),
            pack_id: pack_id.to_owned(),
            compiled_content_hash,
        })
    }

    pub fn frankensim_rev(&self) -> &str {
        &self.frankensim_rev
    }

    pub fn pack_id(&self) -> &str {
        &self.pack_id
    }

    /// fs-matdb's content hash of the compiled pack (under OPEN-DATA-10, of the `parity-unverified` read).
    pub fn compiled_content_hash(&self) -> &[u8; 32] {
        &self.compiled_content_hash
    }
}

/// One axis a re-key adds, spelled as §30.6 spells it: `<axis>_known [0,0]` with no caveat, or
/// `value_qualifier_approximate [1,1]` with its caveat. No other shape exists.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AddedAxis {
    name: String,
    lower: u8,
    upper: u8,
    caveat: Option<String>,
}

impl AddedAxis {
    /// Validate one added axis against §30.6's two spellings.
    pub fn new(name: &str, lower: u8, upper: u8, caveat: Option<&str>) -> Result<Self> {
        let shape = |why: &str| {
            Err(Error::rejected(format!(
                "added axis {name:?} [{lower},{upper}] caveat {caveat:?} is not spelled as §30.6 spells it: {why}"
            )))
        };
        if name == APPROXIMATE_AXIS {
            if (lower, upper) != (1, 1) {
                return shape("value_qualifier_approximate is [1,1]");
            }
            match caveat {
                Some(c) if is_identifier(c) => {}
                _ => return shape("value_qualifier_approximate carries its caveat"),
            }
        } else {
            let base_ok = name
                .strip_suffix(KNOWN_SUFFIX)
                .is_some_and(super::keys::is_snake_case);
            if !base_ok {
                return shape("an added axis is `<axis>_known` or value_qualifier_approximate");
            }
            if (lower, upper) != (0, 0) {
                return shape("unknown context is `<axis>_known [0,0]` (INV-ID-03)");
            }
            if caveat.is_some() {
                return shape("a `*_known [0,0]` axis carries no caveat");
            }
        }
        Ok(Self {
            name: name.to_owned(),
            lower,
            upper,
            caveat: caveat.map(str::to_owned),
        })
    }

    /// `<axis>_known [0,0]`.
    pub fn unknown(name: &str) -> Result<Self> {
        Self::new(name, 0, 0, None)
    }

    /// `value_qualifier_approximate [1,1]` with `caveat`.
    pub fn approximate(caveat: &str) -> Result<Self> {
        Self::new(APPROXIMATE_AXIS, 1, 1, Some(caveat))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The bounds as the record states them.
    pub fn bounds(&self) -> (u8, u8) {
        (self.lower, self.upper)
    }

    pub fn caveat(&self) -> Option<&str> {
        self.caveat.as_deref()
    }

    /// Whether this is an unknown-context axis (`*_known [0,0]`).
    pub fn is_unknown_context(&self) -> bool {
        self.name.ends_with(KNOWN_SUFFIX)
    }
}

impl Field for AddedAxis {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.name);
        encoder.field(&self.lower);
        encoder.field(&self.upper);
        encoder.field(&self.caveat);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let name: String = decoder.field()?;
        let lower: u8 = decoder.field()?;
        let upper: u8 = decoder.field()?;
        let caveat: Option<String> = decoder.field()?;
        Self::new(&name, lower, upper, caveat.as_deref())
            .map_err(|e| codec::malformed(&e.to_string()))
    }
}

/// The fields of a record, for building one. [`Rekey::new`] validates them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekeyFields {
    pub pack: PackRef,
    pub claim_id: String,
    pub source_key: String,
    pub compiled_key: String,
    pub target_key: String,
    pub method_family: MethodFamily,
    pub added_axes: Vec<AddedAxis>,
    pub source_label: Option<String>,
    pub anchor_eligible: bool,
}

/// A validated `rekey.v1` record. Its added axes are held sorted by name, each name once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rekey {
    fields: RekeyFields,
}

impl Rekey {
    /// Rejects a missing or malformed identifier field (claim id, either key spelling, target key, source label), a
    /// source label spelled as the text form's [`NO_LABEL`], an empty added-axis list, and an axis named twice. Added
    /// axes are sorted by name.
    pub fn new(mut fields: RekeyFields) -> Result<Self> {
        identifier("claim_id", &fields.claim_id)?;
        identifier("source_key", &fields.source_key)?;
        identifier("compiled_key", &fields.compiled_key)?;
        identifier("target_key", &fields.target_key)?;
        if let Some(label) = &fields.source_label {
            identifier("source_label", label)?;
            if label == NO_LABEL {
                return Err(Error::rejected(format!(
                    "rekey.v1 field `source_label` = {label:?} is the text form's \"no label\"; a source label is the \
                     original key name"
                )));
            }
        }
        if fields.added_axes.is_empty() {
            return Err(Error::rejected(
                "rekey.v1 field `added_axis` is missing: a re-key adds the unknown context it carries (§30.6)",
            ));
        }
        fields.added_axes.sort();
        let mut names = BTreeSet::new();
        for axis in &fields.added_axes {
            if !names.insert(axis.name.as_str()) {
                return Err(Error::rejected(format!(
                    "added axis {:?} appears twice",
                    axis.name
                )));
            }
        }
        Ok(Self { fields })
    }

    /// The fields (a copy), for building a changed record.
    pub fn to_fields(&self) -> RekeyFields {
        self.fields.clone()
    }

    pub fn pack(&self) -> &PackRef {
        &self.fields.pack
    }

    pub fn claim_id(&self) -> &str {
        &self.fields.claim_id
    }

    pub fn source_key(&self) -> &str {
        &self.fields.source_key
    }

    pub fn compiled_key(&self) -> &str {
        &self.fields.compiled_key
    }

    pub fn target_key(&self) -> &str {
        &self.fields.target_key
    }

    pub fn method_family(&self) -> MethodFamily {
        self.fields.method_family
    }

    /// The added axes, sorted by name.
    pub fn added_axes(&self) -> &[AddedAxis] {
        &self.fields.added_axes
    }

    pub fn source_label(&self) -> Option<&str> {
        self.fields.source_label.as_deref()
    }

    pub fn anchor_eligible(&self) -> bool {
        self.fields.anchor_eligible
    }

    /// The content address.
    pub fn id(&self) -> Id<RekeyKind> {
        Id::of(self)
    }

    /// The file name a record has in `data/chemreg/rekey/`: its pack-safe address plus `.tsv`.
    pub fn file_name(&self) -> String {
        format!("{}.tsv", self.id().pack_safe())
    }

    /// Validate against the key registry: the target is a registered key name; a method-named target agrees with
    /// `method_family`; `anchor_eligible` only on the §8.2 anchor key from a row whose method and heating rate are
    /// stated (§8.5; OPEN-ID-01: an added `heating_rate_known [0,0]` means the rate is unknown, with no default).
    pub fn validate<'r>(&self, keys: &'r KeyRegistry) -> Result<&'r KeyEntry> {
        let target = keys.entry(self.target_key()).ok_or_else(|| {
            Error::rejected(format!(
                "rekey.v1 target key {:?} is not in the key registry",
                self.target_key()
            ))
        })?;
        if target.method() != MethodFamily::Unstated && target.method() != self.method_family() {
            return Err(Error::rejected(format!(
                "target {} is a {} key but the record's method_family is {}; a method that changes the quantity is \
                 in the key (INV-ID-01)",
                target.name(),
                target.method().as_str(),
                self.method_family().as_str()
            )));
        }
        if self.anchor_eligible() {
            if target.anchor() == AnchorRole::Never {
                return Err(Error::rejected(format!(
                    "anchor_eligible on the legacy key {}: it never anchors (INV-ID-06; KILL-ID-01)",
                    target.name()
                )));
            }
            if self.method_family() == MethodFamily::Unstated {
                return Err(Error::rejected(
                    "anchor_eligible on a method-unstated row (KILL-ID-01)",
                ));
            }
            if target.anchor() != AnchorRole::AnchorKey {
                return Err(Error::rejected(format!(
                    "anchor_eligible on {}, which §8.2 does not name as the anchor key",
                    target.name()
                )));
            }
            let rate_unknown = format!("{HEATING_RATE}{KNOWN_SUFFIX}");
            if target.requires_heating_rate()
                && self.added_axes().iter().any(|a| a.name() == rate_unknown)
            {
                return Err(Error::rejected(format!(
                    "anchor_eligible on {} with {rate_unknown} [0,0]: an anchor is a midpoint at a stated heating \
                     rate (§8.5) and there is no default rate (OPEN-ID-01)",
                    target.name()
                )));
            }
        }
        Ok(target)
    }

    /// The canonical text form (one field per line, added axes sorted, trailing newline).
    pub fn to_text(&self) -> String {
        let f = &self.fields;
        let mut out = format!(
            "{SCHEMA}\nfrankensim_rev\t{}\npack_id\t{}\ncompiled_content_hash\tb3:{}\nclaim_id\t{}\nsource_key\t{}\n\
             compiled_key\t{}\ntarget_key\t{}\nmethod_family\t{}\n",
            f.pack.frankensim_rev,
            f.pack.pack_id,
            hex32(&f.pack.compiled_content_hash),
            f.claim_id,
            f.source_key,
            f.compiled_key,
            f.target_key,
            f.method_family.as_str()
        );
        for axis in &f.added_axes {
            out.push_str(&format!(
                "added_axis\t{}\t{}\t{}",
                axis.name, axis.lower, axis.upper
            ));
            if let Some(caveat) = &axis.caveat {
                out.push('\t');
                out.push_str(caveat);
            }
            out.push('\n');
        }
        out.push_str(&format!(
            "source_label\t{}\nanchor_eligible\t{}\n",
            f.source_label.as_deref().unwrap_or("-"),
            f.anchor_eligible
        ));
        out
    }

    /// Parse the canonical text form. Rejects a missing, repeated, misordered or unknown field, a value that does not
    /// parse, and any text that is not exactly [`Rekey::to_text`] of the record it describes.
    pub fn parse_text(text: &str) -> Result<Self> {
        let mut lines = text.split_terminator('\n');
        if lines.next() != Some(SCHEMA) {
            return Err(Error::rejected(format!(
                "rekey.v1 text does not start with the schema line {SCHEMA}"
            )));
        }
        let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
        let mut at = 0usize;
        let rev = take(&rows, &mut at, "frankensim_rev")?;
        let pack_id = take(&rows, &mut at, "pack_id")?;
        let hash_text = take(&rows, &mut at, "compiled_content_hash")?;
        let hash = hash_text
            .strip_prefix("b3:")
            .and_then(parse_hex32)
            .ok_or_else(|| {
                Error::rejected(format!(
                    "rekey.v1 field `compiled_content_hash` = {hash_text:?} is not b3:<64 lowercase hex>"
                ))
            })?;
        let claim_id = take(&rows, &mut at, "claim_id")?;
        let source_key = take(&rows, &mut at, "source_key")?;
        let compiled_key = take(&rows, &mut at, "compiled_key")?;
        let target_key = take(&rows, &mut at, "target_key")?;
        let family_text = take(&rows, &mut at, "method_family")?;
        let method_family = MethodFamily::parse(&family_text).ok_or_else(|| {
            Error::rejected(format!(
                "rekey.v1 method_family {family_text:?} is not one of dsc, dma, tma, calorimetry, unstated"
            ))
        })?;
        let mut added_axes = Vec::new();
        while let Some(cells) = rows.get(at)
            && cells[0] == "added_axis"
        {
            let bound = |s: &str| -> Result<u8> {
                match s {
                    "0" => Ok(0),
                    "1" => Ok(1),
                    _ => Err(Error::rejected(format!(
                        "added axis bound {s:?} is neither 0 nor 1"
                    ))),
                }
            };
            let axis = match cells[..] {
                [_, name, lo, hi] => AddedAxis::new(name, bound(lo)?, bound(hi)?, None)?,
                [_, name, lo, hi, caveat] => {
                    AddedAxis::new(name, bound(lo)?, bound(hi)?, Some(caveat))?
                }
                _ => {
                    return Err(Error::rejected(
                        "an added_axis line is `added_axis <name> <lo> <hi> [<caveat>]`",
                    ));
                }
            };
            added_axes.push(axis);
            at += 1;
        }
        let label = take(&rows, &mut at, "source_label")?;
        let anchor = take(&rows, &mut at, "anchor_eligible")?;
        if at != rows.len() {
            return Err(Error::rejected(format!(
                "rekey.v1 text has an unknown or extra field line {}",
                at + 1
            )));
        }
        let anchor_eligible = match anchor.as_str() {
            "false" => false,
            "true" => true,
            other => {
                return Err(Error::rejected(format!(
                    "rekey.v1 anchor_eligible {other:?} is neither true nor false"
                )));
            }
        };
        let record = Self::new(RekeyFields {
            pack: PackRef::new(&rev, &pack_id, hash)?,
            claim_id,
            source_key,
            compiled_key,
            target_key,
            method_family,
            added_axes,
            source_label: (label != "-").then_some(label),
            anchor_eligible,
        })?;
        if record.to_text() != text {
            return Err(Error::rejected(
                "rekey.v1 text is not in canonical form (axis order, spacing or trailing newline)",
            ));
        }
        Ok(record)
    }
}

/// A 32-byte digest as one framed field.
struct Hash32([u8; 32]);

impl Field for Hash32 {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.raw::<32>()?))
    }
}

impl Canonical for Rekey {
    type Kind = RekeyKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        let f = &self.fields;
        encoder.str_field(&f.pack.frankensim_rev);
        encoder.str_field(&f.pack.pack_id);
        encoder.field(&Hash32(f.pack.compiled_content_hash));
        encoder.str_field(&f.claim_id);
        encoder.str_field(&f.source_key);
        encoder.str_field(&f.compiled_key);
        encoder.str_field(&f.target_key);
        encoder.str_field(f.method_family.as_str());
        encoder.field(&f.added_axes);
        encoder.field(&f.source_label);
        encoder.field(&f.anchor_eligible);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let malformed = |e: Error| codec::malformed(&e.to_string());
        let rev: String = decoder.field()?;
        let pack_id: String = decoder.field()?;
        let hash: Hash32 = decoder.field()?;
        let claim_id: String = decoder.field()?;
        let source_key: String = decoder.field()?;
        let compiled_key: String = decoder.field()?;
        let target_key: String = decoder.field()?;
        let family: String = decoder.field()?;
        let added_axes: Vec<AddedAxis> = decoder.field()?;
        let source_label: Option<String> = decoder.field()?;
        let anchor_eligible: bool = decoder.field()?;
        let method_family = MethodFamily::parse(&family).ok_or_else(|| {
            codec::malformed(&format!("method_family {family:?} is not one of the five"))
        })?;
        if added_axes.windows(2).any(|w| w[0] >= w[1]) {
            return Err(codec::malformed(
                "added axes are not in strictly ascending order",
            ));
        }
        Self::new(RekeyFields {
            pack: PackRef::new(&rev, &pack_id, hash.0).map_err(malformed)?,
            claim_id,
            source_key,
            compiled_key,
            target_key,
            method_family,
            added_axes,
            source_label,
            anchor_eligible,
        })
        .map_err(malformed)
    }
}

/// Read every record in `dir` (BD-055.03's `data/chemreg/rekey/`), in file-name order. Rejects any entry that is not
/// a file named `fchem.rekey.<hex64>.tsv`, a file that does not parse, and a file whose name is not its record's
/// content address. Records are not validated against a key registry here; call [`Rekey::validate`].
pub fn load_dir(dir: &Path) -> Result<Vec<Rekey>> {
    let listing = std::fs::read_dir(dir)
        .map_err(|e| Error::rejected(format!("cannot list {}: {e}", dir.display())))?;
    let mut paths = Vec::new();
    for entry in listing {
        let entry =
            entry.map_err(|e| Error::rejected(format!("cannot list {}: {e}", dir.display())))?;
        paths.push(entry.path());
    }
    paths.sort();
    let mut records = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        if !path.is_file() || !name.starts_with("fchem.rekey.") || !name.ends_with(".tsv") {
            return Err(Error::rejected(format!(
                "{} is not a rekey.v1 record file (fchem.rekey.<hex64>.tsv)",
                path.display()
            )));
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| Error::rejected(format!("cannot read {}: {e}", path.display())))?;
        let record = Rekey::parse_text(&text)?;
        if record.file_name() != name {
            return Err(Error::rejected(format!(
                "{} holds the record whose address is {}",
                path.display(),
                record.file_name()
            )));
        }
        records.push(record);
    }
    Ok(records)
}
