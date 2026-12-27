//! Re-key on read: the five `seed-v1` Tg rows through their `rekey.v1` records (BD-055.04, BD-055.05, BD-055.06;
//! plan §8.5, §8.7, §30.6, §30.7; INV-ID-03, INV-ID-07; G-ID-02; KILL-ID-01; ADR-019).
//!
//! FrankenSim is read-only. A seed pack is read under OPEN-DATA-10 ([`SourcePack::read_seed`], `parity-unverified`),
//! and each of its `properties.tsv` rows that a `data/chemreg` `rekey.v1` record names by `(pack, claim id, original
//! key)` is presented re-keyed: its target key, every added axis exactly as the record states it (`*_known [0,0]`, or
//! `value_qualifier_approximate [1,1]` with its caveat; never dropped, absent or zero: INV-ID-03) and its source
//! label. The source bytes are never touched (INV-ID-07): the re-key is a view over them.
//!
//! Lossless (§8.5): the map `(pack, claim id, original key) → (target key, added axes, source label)` must be
//! injective ([`injectivity_collisions`]), and its inverse ([`Rekeyer::invert`]) gives back the pack, the claim id and
//! the original key, from which the pinned source reproduces the row byte for byte. Re-applying the re-key to its own
//! output changes nothing ([`Rekeyer::apply_rows`]). The image excludes the pack and the claim id, as §8.5 states it,
//! so injectivity is a property of the whole record set: two rows anywhere that map to one image are refused.
//!
//! A re-key creates no observation, no anchor and no colour (NL-03; ADR-019). A [`RekeyedClaim`] carries no
//! `ClaimOrigin` and no `ObservationDataset`, and nothing converts a [`RekeyView`] into an `EmitRequest`. BD-055.04
//! step 3 runs the no-laundering checks that apply to a view over the view ([`RekeyView::check_offer`]: NL-03,
//! INV-DATA-05, NL-01, NL-02), so an offer to write re-keyed rows as a pack refuses. A re-key view is not a pack, so
//! it keeps these checks rather than running the BD-053 `lint::Registry` harness (which reads pack files: NL-04's
//! rights, NL-05's provenance chains, NL-08's sidecar). A record marked `anchor_eligible` on the legacy key or on a
//! method-unstated row is rejected before it applies.
//!
//! KILL-ID-01 ([`evaluate_kill_id_01`]): fires when a re-key is not invertible or creates an anchor from a
//! method-unstated row. A fired kill blocks the re-key ([`rekey_gated`]) and serves Tg rows only through the legacy
//! key, with the §51.1 fallback recorded verbatim and the three §54.0 rule 7 status fields kept apart
//! ([`KillStatus`]).
//!
//! Under the OPEN-DATA-10 default the five rows resolve under the `data/chemreg` store seal over their records
//! ([`SealedRekeys`]): upstream packs never enter `data/chemdb` (INV-DATA-05), and each record binds its pack's
//! compiled content hash. Committing `data/chemreg/SEAL` is BD-056's.

use super::{Parity, read_seed_files};
use crate::emit::material_tsv::{self, MANIFEST_FILE, SOURCE_FILE, TsvFiles};
use crate::lint;
use crate::pack::{PackId, PackRole};
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::ClaimOrigin;
use fchem_registry::{
    AddedAxis, AnchorRole, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED, MethodFamily, PackRef,
    RecordStore, Rekey, StoreSeal,
};
use fs_matdb::{ClaimId, NormalizedPack};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The §51.1 KILL-ID-01 fallback, verbatim.
pub const KILL_ID_01_FALLBACK: &str =
    "Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03";

fn rekey_refusal(why: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(Rule::Rekey, why, repair)
}

/// §30.2's `UpstreamPackRef`: `(frankensim rev, pack_id, compiled content hash)`. The hash is fs-matdb's content hash
/// of the compiled pack; under OPEN-DATA-10 that is this crate's `parity-unverified` read, not FrankenSim's compiler.
/// Its own `upstream` identity encoding is not built here (BD-055 needs only the triple).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UpstreamPackRef {
    frankensim_rev: String,
    pack_id: String,
    compiled_content_hash: [u8; 32],
}

impl UpstreamPackRef {
    /// The ref of a compiled pack read at `frankensim_rev`.
    pub fn of(frankensim_rev: &str, pack: &NormalizedPack) -> Self {
        Self {
            frankensim_rev: frankensim_rev.to_owned(),
            pack_id: pack.pack_id().to_owned(),
            compiled_content_hash: *pack.content_hash().as_bytes(),
        }
    }

    /// The triple as `upstream.lock` records it (BD-056.01).
    pub fn new(frankensim_rev: &str, pack_id: &str, compiled_content_hash: [u8; 32]) -> Self {
        Self {
            frankensim_rev: frankensim_rev.to_owned(),
            pack_id: pack_id.to_owned(),
            compiled_content_hash,
        }
    }

    /// The triple a `rekey.v1` record carries.
    pub fn from_record(pack: &PackRef) -> Self {
        Self {
            frankensim_rev: pack.frankensim_rev().to_owned(),
            pack_id: pack.pack_id().to_owned(),
            compiled_content_hash: *pack.compiled_content_hash(),
        }
    }

    /// The triple as a record field (rejects a malformed rev or pack id).
    pub fn to_record(&self) -> Result<PackRef> {
        PackRef::new(
            &self.frankensim_rev,
            &self.pack_id,
            self.compiled_content_hash,
        )
        .map_err(|e| rekey_refusal(e.to_string(), "use a 40-hex rev and an xtask pack id"))
    }

    pub fn frankensim_rev(&self) -> &str {
        &self.frankensim_rev
    }

    pub fn pack_id(&self) -> &str {
        &self.pack_id
    }

    pub fn compiled_content_hash(&self) -> &[u8; 32] {
        &self.compiled_content_hash
    }
}

/// One `properties.tsv` claim as its bytes stand: the claim id, the key as the source spells it, and its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRow {
    claim_id: String,
    key: String,
    lines: Vec<(usize, Vec<u8>)>,
}

impl SourceRow {
    pub fn claim_id(&self) -> &str {
        &self.claim_id
    }

    /// The key as `properties.tsv` spells it (the source spelling).
    pub fn key(&self) -> &str {
        &self.key
    }

    /// `(1-based line number, exact line bytes without the newline)`: the `scalar` line first, then its `uncertainty`
    /// and `validity` lines in file order.
    pub fn lines(&self) -> &[(usize, Vec<u8>)] {
        &self.lines
    }

    /// The `scalar` line.
    pub fn scalar_line(&self) -> (usize, &[u8]) {
        let (n, bytes) = &self.lines[0];
        (*n, bytes)
    }
}

fn cells(line: &[u8]) -> Vec<&[u8]> {
    line.split(|b| *b == b'\t').collect()
}

fn utf8(bytes: &[u8], what: &str) -> Result<String> {
    String::from_utf8(bytes.to_vec()).map_err(|_| {
        Refusal::new(
            Rule::EmitGrammar,
            format!("{what} is not UTF-8"),
            "read only packs the material-tsv-v1 reader admits",
        )
    })
}

/// The claims of a `properties.tsv`, by scanning its bytes (the reader has already admitted the grammar).
fn scan_rows(source: &[u8]) -> Result<Vec<SourceRow>> {
    let lines: Vec<(usize, &[u8])> = source
        .split(|b| *b == b'\n')
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .collect();
    let mut rows: Vec<SourceRow> = Vec::new();
    let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
    for (n, line) in &lines {
        let c = cells(line);
        if c[0] == b"scalar" && c.len() == 7 {
            let claim_id = utf8(c[1], "claim id")?;
            if by_id.insert(claim_id.clone(), rows.len()).is_some() {
                return Err(rekey_refusal(
                    format!("claim id {claim_id:?} appears twice"),
                    "read only packs the material-tsv-v1 reader admits",
                ));
            }
            rows.push(SourceRow {
                claim_id,
                key: utf8(c[3], "property key")?,
                lines: vec![(*n, line.to_vec())],
            });
        }
    }
    for (n, line) in &lines {
        let c = cells(line);
        if (c[0] == b"uncertainty" || c[0] == b"validity") && c.len() > 1 {
            let claim_id = utf8(c[1], "claim id")?;
            if let Some(i) = by_id.get(&claim_id) {
                rows[*i].lines.push((*n, line.to_vec()));
            }
        }
    }
    Ok(rows)
}

/// One upstream pack as the re-key reads it: its ref, its pinned files (untouched), the compiled pack and its rows.
#[derive(Clone, Debug)]
pub struct SourcePack {
    reference: UpstreamPackRef,
    parity: Parity,
    files: TsvFiles,
    pack: NormalizedPack,
    rows: Vec<SourceRow>,
    property_map: BTreeMap<String, String>,
}

impl SourcePack {
    /// Read a seed-v1 Tg pack under OPEN-DATA-10 (BLAKE3-pinned files, `parity-unverified`).
    pub fn read_seed(frankensim: &Path, pack_id: &str) -> Result<Self> {
        let (imported, files) = read_seed_files(frankensim, pack_id)?;
        Self::build(
            super::FRANKENSIM_REV,
            imported.parity,
            files,
            imported.material.pack,
        )
    }

    /// Read a pack from its TSV files (synthetic packs in tests), recorded at `frankensim_rev`, `parity-unverified`.
    pub fn from_tsv(frankensim_rev: &str, files: TsvFiles) -> Result<Self> {
        let material = material_tsv::read(&files)?;
        Self::build(frankensim_rev, Parity::Unverified, files, material.pack)
    }

    fn build(rev: &str, parity: Parity, files: TsvFiles, pack: NormalizedPack) -> Result<Self> {
        let missing = |f: &str| {
            Refusal::new(
                Rule::EmitGrammar,
                format!("pack files lack {f}"),
                "read the pack's manifest.tsv and properties.tsv",
            )
        };
        let manifest = files
            .files
            .get(MANIFEST_FILE)
            .ok_or_else(|| missing(MANIFEST_FILE))?;
        let source = files
            .files
            .get(SOURCE_FILE)
            .ok_or_else(|| missing(SOURCE_FILE))?;
        let mut property_map = BTreeMap::new();
        for line in manifest.split(|b| *b == b'\n') {
            let c = cells(line);
            if c[0] == b"property" && c.len() == 4 {
                property_map.insert(utf8(c[1], "manifest property")?, utf8(c[2], "target")?);
            }
        }
        let rows = scan_rows(source)?;
        Ok(Self {
            reference: UpstreamPackRef::of(rev, &pack),
            parity,
            files,
            pack,
            rows,
            property_map,
        })
    }

    pub fn reference(&self) -> &UpstreamPackRef {
        &self.reference
    }

    pub fn parity(&self) -> Parity {
        self.parity
    }

    pub fn rows(&self) -> &[SourceRow] {
        &self.rows
    }

    pub fn row(&self, claim_id: &str) -> Option<&SourceRow> {
        self.rows.iter().find(|r| r.claim_id == claim_id)
    }

    pub fn manifest_bytes(&self) -> &[u8] {
        self.files
            .files
            .get(MANIFEST_FILE)
            .map_or(&[], Vec::as_slice)
    }

    pub fn source_bytes(&self) -> &[u8] {
        self.files.files.get(SOURCE_FILE).map_or(&[], Vec::as_slice)
    }

    pub fn compiled(&self) -> &NormalizedPack {
        &self.pack
    }

    /// The compiled name of a source key, read from this pack's own manifest: its `property` mapping (manifest v2+),
    /// else the key itself (a manifest maps each property to itself unless it says otherwise; §30.4 rule 6).
    pub fn compiled_key(&self, source_key: &str) -> String {
        self.property_map
            .get(source_key)
            .cloned()
            .unwrap_or_else(|| source_key.to_owned())
    }

    /// The one compiled claim under `compiled_key`, with its fs-matdb claim id and value bits.
    fn compiled_claim(&self, compiled_key: &str) -> Result<(ClaimId, u64)> {
        let found: Vec<(ClaimId, u64)> = self
            .pack
            .claims()
            .claims_ordered()
            .filter(|(_, c)| c.key.name() == compiled_key)
            .map(|(id, c)| {
                let bits = match c.value {
                    fs_matdb::PropertyValue::Scalar { value, .. } => value.to_bits(),
                    _ => u64::MAX,
                };
                (id, bits)
            })
            .collect();
        match found[..] {
            [one] => Ok(one),
            _ => Err(rekey_refusal(
                format!(
                    "{}: the compiled pack holds {} claims under {compiled_key:?}; the row cannot be linked to one",
                    self.reference.pack_id,
                    found.len()
                ),
                "re-key a pack whose compiled key names one claim",
            )),
        }
    }
}

/// The image of a re-key (§8.5): `(target key, added axes, source label)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Image {
    pub target_key: String,
    pub added_axes: Vec<AddedAxis>,
    pub source_label: Option<String>,
}

impl Image {
    pub fn of(record: &Rekey) -> Self {
        Self {
            target_key: record.target_key().to_owned(),
            added_axes: record.added_axes().to_vec(),
            source_label: record.source_label().map(str::to_owned),
        }
    }
}

/// The preimage of a re-key (§8.5): `(pack, claim id, original key)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Preimage {
    pub pack: UpstreamPackRef,
    pub claim_id: String,
    pub original_key: String,
}

/// Every pair of records (by index) whose images coincide: the map is injective exactly when this is empty.
pub fn injectivity_collisions(records: &[Rekey]) -> Vec<(usize, usize)> {
    let mut seen: BTreeMap<Image, usize> = BTreeMap::new();
    let mut collisions = Vec::new();
    for (i, record) in records.iter().enumerate() {
        let image = Image::of(record);
        match seen.get(&image) {
            Some(first) => collisions.push((*first, i)),
            None => {
                seen.insert(image, i);
            }
        }
    }
    collisions
}

/// A row in the shape the re-key maps: the key it is read under, the axes and the source label it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedRow {
    pub pack: UpstreamPackRef,
    pub claim_id: String,
    pub key: String,
    pub axes: Vec<AddedAxis>,
    pub source_label: Option<String>,
}

impl KeyedRow {
    /// A row as its source spells it: no added axes, no label.
    pub fn source(pack: &UpstreamPackRef, row: &SourceRow) -> Self {
        Self {
            pack: pack.clone(),
            claim_id: row.claim_id.clone(),
            key: row.key.clone(),
            axes: Vec::new(),
            source_label: None,
        }
    }
}

/// A re-keyed claim: the record's re-key over an untouched source row. No origin, no observation, no colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekeyedClaim {
    pack: UpstreamPackRef,
    record: Rekey,
    row: SourceRow,
    upstream_claim: ClaimId,
    value_bits: u64,
}

impl RekeyedClaim {
    pub fn pack(&self) -> &UpstreamPackRef {
        &self.pack
    }

    /// The record that re-keyed this row.
    pub fn record(&self) -> &Rekey {
        &self.record
    }

    /// The upstream claim id (the `properties.tsv` scalar id), unchanged.
    pub fn claim_id(&self) -> &str {
        &self.row.claim_id
    }

    pub fn source_key(&self) -> &str {
        self.record.source_key()
    }

    pub fn compiled_key(&self) -> &str {
        self.record.compiled_key()
    }

    pub fn target_key(&self) -> &str {
        self.record.target_key()
    }

    pub fn method_family(&self) -> MethodFamily {
        self.record.method_family()
    }

    /// Every axis the record adds, as the record states it.
    pub fn added_axes(&self) -> &[AddedAxis] {
        self.record.added_axes()
    }

    pub fn source_label(&self) -> Option<&str> {
        self.record.source_label()
    }

    /// Always false for a record that passed validation on the legacy key or a method-unstated row.
    pub fn anchor_eligible(&self) -> bool {
        self.record.anchor_eligible()
    }

    /// fs-matdb's id of the compiled claim the row reads as (parity-unverified under OPEN-DATA-10).
    pub fn upstream_claim(&self) -> ClaimId {
        self.upstream_claim
    }

    /// The compiled value's IEEE-754 bits (unchanged by the re-key).
    pub fn value_bits(&self) -> u64 {
        self.value_bits
    }

    pub fn image(&self) -> Image {
        Image::of(&self.record)
    }
}

/// The re-keyed view of a set of packs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekeyView {
    claims: Vec<RekeyedClaim>,
}

impl RekeyView {
    pub fn claims(&self) -> &[RekeyedClaim] {
        &self.claims
    }

    /// Re-keyed claims that would be offered as anchors. Zero for every record set that passes validation on legacy or
    /// method-unstated rows; G-ID-02 asserts it is zero.
    pub fn anchors_created(&self) -> usize {
        self.claims.iter().filter(|c| c.anchor_eligible()).count()
    }

    /// BD-055.04 step 3, the no-laundering checks that apply to a view: an offer to write this view as a pack of `role`
    /// with `origin` at `target` runs NL-03 ([`lint::check_not_frankensim`]), INV-DATA-05 ([`lint::check_not_chemdb`]:
    /// rows derived from upstream packs never enter `data/chemdb`, whose partitions hold every observation pack,
    /// §32.4), NL-01 ([`lint::check_role`]: an observation or reference pack takes only a `Measured` origin, which only
    /// fchem-claim's ingest capability mints, and the re-key path holds none) and NL-02 ([`PackId::parse`] on each
    /// upstream pack id), in that order, and returns the first refusal. `Ok` names an offer outside every corpus
    /// partition, so it is never an observation row. The BD-053 `lint::Registry` harness reads pack files (rights,
    /// provenance chains, sidecar), which a view does not have, so it is not run here.
    pub fn check_offer(&self, role: PackRole, origin: &ClaimOrigin, target: &Path) -> Result<()> {
        let destination = lint::placement_target(target)?;
        lint::check_not_frankensim(&destination)?;
        lint::check_not_chemdb(&destination)?;
        lint::check_role(role, origin)?;
        let ids: BTreeSet<&str> = self
            .claims
            .iter()
            .map(|c| c.pack.pack_id.as_str())
            .collect();
        for id in ids {
            PackId::parse(id)?;
        }
        Ok(())
    }
}

/// A validated, indexed, injective record set.
#[derive(Clone, Debug)]
pub struct Rekeyer {
    records: Vec<Rekey>,
    index: BTreeMap<(UpstreamPackRef, String, String), usize>,
    inverse: BTreeMap<Image, usize>,
}

impl Rekeyer {
    /// Validate every record against the key registry, index it under both spellings and build the inverse. Refuses an
    /// invalid record (including `anchor_eligible` on the legacy key or a method-unstated row), two records naming one
    /// `(pack, claim id)`, and a non-injective set (KILL-ID-01).
    pub fn new(records: Vec<Rekey>, keys: &KeyRegistry) -> Result<Self> {
        let mut index = BTreeMap::new();
        let mut rows: BTreeMap<(UpstreamPackRef, String), usize> = BTreeMap::new();
        for (i, record) in records.iter().enumerate() {
            record.validate(keys).map_err(|e| {
                rekey_refusal(
                    format!("rekey.v1 record {}: {e}", record.id()),
                    "correct the record in data/chemreg/rekey/ (a new record: records are content-addressed)",
                )
            })?;
            let pack = UpstreamPackRef::from_record(record.pack());
            // One record per row: a claim id names one row, so a second record on it could only re-key the first
            // record's output (and break idempotence) or match nothing.
            if let Some(other) = rows.insert((pack.clone(), record.claim_id().to_owned()), i) {
                return Err(rekey_refusal(
                    format!(
                        "records {} and {} both re-key {}/{}",
                        records[other].id(),
                        record.id(),
                        pack.pack_id,
                        record.claim_id()
                    ),
                    "keep one record per (pack, claim id)",
                ));
            }
            for spelling in [record.source_key(), record.compiled_key()] {
                let key = (
                    pack.clone(),
                    record.claim_id().to_owned(),
                    spelling.to_owned(),
                );
                if let Some(other) = index.insert(key, i)
                    && other != i
                {
                    return Err(rekey_refusal(
                        format!(
                            "records {} and {} both re-key {}/{} under {spelling:?}",
                            records[other].id(),
                            record.id(),
                            pack.pack_id,
                            record.claim_id()
                        ),
                        "keep one record per (pack, claim id, original key)",
                    ));
                }
            }
        }
        if let Some((a, b)) = injectivity_collisions(&records).first() {
            return Err(rekey_refusal(
                format!(
                    "not injective: records {} and {} map to one (target key, added axes, source label); the inverse \
                     cannot recover the row (KILL-ID-01)",
                    records[*a].id(),
                    records[*b].id()
                ),
                "keep the source label that tells the rows apart (§30.6), or block the re-key",
            ));
        }
        let inverse = records
            .iter()
            .enumerate()
            .map(|(i, r)| (Image::of(r), i))
            .collect();
        Ok(Self {
            records,
            index,
            inverse,
        })
    }

    pub fn records(&self) -> &[Rekey] {
        &self.records
    }

    /// The record a `(pack, claim id, key)` names, by either recorded key spelling.
    pub fn lookup(&self, pack: &UpstreamPackRef, claim_id: &str, key: &str) -> Option<&Rekey> {
        self.index
            .get(&(pack.clone(), claim_id.to_owned(), key.to_owned()))
            .map(|i| &self.records[*i])
    }

    /// The inverse map: the preimage of an image, if a record maps to it.
    pub fn invert(&self, image: &Image) -> Option<Preimage> {
        self.inverse.get(image).map(|i| {
            let r = &self.records[*i];
            Preimage {
                pack: UpstreamPackRef::from_record(r.pack()),
                claim_id: r.claim_id().to_owned(),
                original_key: r.source_key().to_owned(),
            }
        })
    }

    /// The inverse carried back to bytes: the preimage and the row the pinned source holds for it, which must still be
    /// read under the record's original key.
    pub fn inverse_row<'p>(
        &self,
        image: &Image,
        packs: &'p [SourcePack],
    ) -> Result<(Preimage, &'p SourceRow)> {
        let preimage = self.invert(image).ok_or_else(|| {
            rekey_refusal(
                format!("no record maps to the image {image:?}"),
                "invert only images this record set produces",
            )
        })?;
        let pack = packs
            .iter()
            .find(|p| p.reference == preimage.pack)
            .ok_or_else(|| {
                rekey_refusal(
                    format!(
                        "pack {} at the recorded hash was not read",
                        preimage.pack.pack_id
                    ),
                    "read the pack the record names, at its pinned bytes",
                )
            })?;
        let row = pack
            .row(&preimage.claim_id)
            .filter(|r| r.key == preimage.original_key)
            .ok_or_else(|| {
                rekey_refusal(
                    format!(
                        "{} holds no row {} under {:?}",
                        preimage.pack.pack_id, preimage.claim_id, preimage.original_key
                    ),
                    "the source changed: re-pin it, never edit it (INV-ID-07)",
                )
            })?;
        Ok((preimage, row))
    }

    /// The re-key as a map on rows: a row whose `(pack, claim id, key)` a record names takes the record's target key,
    /// the union of its axes with the record's, and its own source label or the record's. Other rows are unchanged.
    /// Applying it to its own output changes nothing.
    pub fn apply_rows(&self, rows: &[KeyedRow]) -> Vec<KeyedRow> {
        rows.iter()
            .map(
                |row| match self.lookup(&row.pack, &row.claim_id, &row.key) {
                    Some(record) => {
                        let axes: BTreeSet<AddedAxis> = row
                            .axes
                            .iter()
                            .chain(record.added_axes())
                            .cloned()
                            .collect();
                        KeyedRow {
                            pack: row.pack.clone(),
                            claim_id: row.claim_id.clone(),
                            key: record.target_key().to_owned(),
                            axes: axes.into_iter().collect(),
                            source_label: row
                                .source_label
                                .clone()
                                .or_else(|| record.source_label().map(str::to_owned)),
                        }
                    }
                    None => row.clone(),
                },
            )
            .collect()
    }

    /// Re-key one source row under `record`, checking the spelling: the row carries the record's source key, and the
    /// pack's own manifest compiles it to the record's compiled key (§30.4 rule 6).
    fn claim(&self, pack: &SourcePack, row: &SourceRow, record: &Rekey) -> Result<RekeyedClaim> {
        if row.key != record.source_key() {
            return Err(rekey_refusal(
                format!(
                    "{}/{}: properties.tsv spells the key {:?}, the record's source spelling is {:?}",
                    pack.reference.pack_id,
                    row.claim_id,
                    row.key,
                    record.source_key()
                ),
                "record the source spelling properties.tsv uses (§30.4 rule 6)",
            ));
        }
        let compiled = pack.compiled_key(&row.key);
        if compiled != record.compiled_key() {
            return Err(rekey_refusal(
                format!(
                    "key spelling drift: {}'s manifest compiles {:?} as {compiled:?}, the record says {:?}",
                    pack.reference.pack_id,
                    row.key,
                    record.compiled_key()
                ),
                "record the compiled spelling the pack's own manifest gives (§30.4 rule 6)",
            ));
        }
        let (upstream_claim, value_bits) = pack.compiled_claim(&compiled)?;
        Ok(RekeyedClaim {
            pack: pack.reference.clone(),
            record: record.clone(),
            row: row.clone(),
            upstream_claim,
            value_bits,
        })
    }

    /// Re-key on read. Every record must re-key exactly one row of the packs given ("all five rows re-key"); a record
    /// whose pack was not read, or was read at other bytes, matches no row and refuses.
    pub fn read(&self, packs: &[SourcePack]) -> Result<RekeyView> {
        let mut used: Vec<Option<String>> = vec![None; self.records.len()];
        let mut claims = Vec::new();
        for pack in packs {
            for row in &pack.rows {
                let Some(i) = self
                    .index
                    .get(&(
                        pack.reference.clone(),
                        row.claim_id.clone(),
                        row.key.clone(),
                    ))
                    .copied()
                else {
                    continue;
                };
                let here = format!("{}/{}", pack.reference.pack_id, row.claim_id);
                if let Some(first) = used[i].replace(here.clone()) {
                    return Err(rekey_refusal(
                        format!(
                            "record {} matches two rows, {first} and {here}",
                            self.records[i].id()
                        ),
                        "a record names exactly one row",
                    ));
                }
                claims.push(self.claim(pack, row, &self.records[i])?);
            }
        }
        if let Some(i) = used.iter().position(Option::is_none) {
            let r = &self.records[i];
            return Err(rekey_refusal(
                format!(
                    "record {} ({}/{} under {:?}) matches no row read: its pack was not read, or was read at other \
                     bytes than its compiled content hash",
                    r.id(),
                    r.pack().pack_id(),
                    r.claim_id(),
                    r.source_key()
                ),
                "read the pinned pack the record names; never edit an upstream pack",
            ));
        }
        Ok(RekeyView { claims })
    }
}

/// The disposition field of §54.0 rule 7 (the values KILL-ID-01 can take).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestDisposition {
    CriterionMet,
    CriterionNotMet,
}

/// The scientific-conclusion field (KILL-ID-01 has no registered rule naming another: `Inconclusive`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScientificConclusion {
    Inconclusive,
}

/// The portfolio-action field: a fired KILL-ID-01 stops the re-key (its fallback names no re-entry criteria, so
/// `Stop` is the fail-closed reading of §54.0 rule 7), an unfired one continues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortfolioAction {
    Continue,
    Stop,
}

impl TestDisposition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CriterionMet => "CriterionMet",
            Self::CriterionNotMet => "CriterionNotMet",
        }
    }
}

impl ScientificConclusion {
    pub const fn as_str(self) -> &'static str {
        "Inconclusive"
    }
}

impl PortfolioAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continue => "Continue",
            Self::Stop => "Stop",
        }
    }
}

const KILL_STATUS_SCHEMA: &str = "fchem.kill-status.v1";

/// KILL-ID-01's status: three separate fields, none relabelled as another (§54.0 rule 7), and the fallback text when
/// the kill fired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillStatus {
    pub disposition: TestDisposition,
    pub conclusion: ScientificConclusion,
    pub action: PortfolioAction,
    pub fallback: Option<String>,
}

impl KillStatus {
    /// The status for a measured kill: fired gives `CriterionNotMet`, `Inconclusive`, `Stop` and the fallback.
    pub fn measured(fired: bool) -> Self {
        Self {
            disposition: if fired {
                TestDisposition::CriterionNotMet
            } else {
                TestDisposition::CriterionMet
            },
            conclusion: ScientificConclusion::Inconclusive,
            action: if fired {
                PortfolioAction::Stop
            } else {
                PortfolioAction::Continue
            },
            fallback: fired.then(|| KILL_ID_01_FALLBACK.to_owned()),
        }
    }

    pub fn fired(&self) -> bool {
        self.disposition == TestDisposition::CriterionNotMet
    }

    /// The record text: one line per field.
    pub fn encode(&self) -> String {
        format!(
            "{KILL_STATUS_SCHEMA}\nkill\tKILL-ID-01\ntest_disposition\t{}\nscientific_conclusion\t{}\nportfolio_action\t{}\n\
             fallback\t{}\n",
            self.disposition.as_str(),
            self.conclusion.as_str(),
            self.action.as_str(),
            self.fallback.as_deref().unwrap_or("-")
        )
    }

    /// Parse a status record. Rejects a record that merges the three fields into one `status`, omits or repeats one,
    /// puts one field's value in another, or pairs them inconsistently (a fired kill without `Stop` and the verbatim
    /// fallback, or an unfired one with them).
    pub fn parse(text: &str) -> Result<Self> {
        let bad = |why: String| {
            rekey_refusal(
                format!("KILL-ID-01 status record: {why}"),
                "write test_disposition, scientific_conclusion and portfolio_action as three fields (§54.0 rule 7)",
            )
        };
        let lines: Vec<&str> = text.split_terminator('\n').collect();
        if lines.first() != Some(&KILL_STATUS_SCHEMA) {
            return Err(bad(format!("no {KILL_STATUS_SCHEMA} schema line")));
        }
        let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
        for line in &lines[1..] {
            let (name, value) = line
                .split_once('\t')
                .ok_or_else(|| bad(format!("line {line:?} is not <field>\\t<value>")))?;
            if fields.insert(name, value).is_some() {
                return Err(bad(format!("field {name} appears twice")));
            }
        }
        if fields.contains_key("status") {
            return Err(bad(
                "a merged `status` field; the three fields are never one status".to_owned(),
            ));
        }
        let names = [
            "kill",
            "test_disposition",
            "scientific_conclusion",
            "portfolio_action",
            "fallback",
        ];
        if let Some(extra) = fields.keys().find(|k| !names.contains(k)) {
            return Err(bad(format!("unknown field {extra}")));
        }
        let get = |name: &str| {
            fields
                .get(name)
                .copied()
                .ok_or_else(|| bad(format!("field {name} is missing")))
        };
        if get("kill")? != "KILL-ID-01" {
            return Err(bad("the kill is not KILL-ID-01".to_owned()));
        }
        let disposition = match get("test_disposition")? {
            "CriterionMet" => TestDisposition::CriterionMet,
            "CriterionNotMet" => TestDisposition::CriterionNotMet,
            other => return Err(bad(format!("test_disposition {other:?}"))),
        };
        let conclusion = match get("scientific_conclusion")? {
            "Inconclusive" => ScientificConclusion::Inconclusive,
            other => return Err(bad(format!("scientific_conclusion {other:?}"))),
        };
        let action = match get("portfolio_action")? {
            "Continue" => PortfolioAction::Continue,
            "Stop" => PortfolioAction::Stop,
            other => return Err(bad(format!("portfolio_action {other:?}"))),
        };
        let fallback = match get("fallback")? {
            "-" => None,
            text => Some(text.to_owned()),
        };
        let status = Self {
            disposition,
            conclusion,
            action,
            fallback,
        };
        if status != Self::measured(status.fired()) {
            return Err(bad(format!(
                "inconsistent fields: {} with {} and fallback {:?}",
                status.disposition.as_str(),
                status.action.as_str(),
                status.fallback
            )));
        }
        if status.encode() != text {
            return Err(bad("not in canonical form".to_owned()));
        }
        Ok(status)
    }
}

/// KILL-ID-01 measured on a record set and the packs it names: both trigger arms, and the status they give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillId01 {
    pub status: KillStatus,
    /// Findings of the "not invertible" arm (empty when it does not fire).
    pub non_invertible: Vec<String>,
    /// Findings of the "anchor from a method-unstated row" arm (empty when it does not fire).
    pub unstated_anchors: Vec<String>,
}

/// Measure KILL-ID-01's two triggers. Not invertible: two records share an image, two records name one `(pack, claim
/// id, key)`, or a record matches no row or more than one row of the packs. An anchor from a method-unstated row: a
/// record marked `anchor_eligible` whose `method_family` is `unstated` or whose target is the legacy key.
pub fn evaluate_kill_id_01(
    records: &[Rekey],
    keys: &KeyRegistry,
    packs: &[SourcePack],
) -> KillId01 {
    let mut non_invertible = Vec::new();
    for (a, b) in injectivity_collisions(records) {
        non_invertible.push(format!(
            "records {} and {} share one image",
            records[a].id(),
            records[b].id()
        ));
    }
    let mut claimed: BTreeMap<(UpstreamPackRef, String, String), usize> = BTreeMap::new();
    for (i, r) in records.iter().enumerate() {
        let pack = UpstreamPackRef::from_record(r.pack());
        for spelling in [r.source_key(), r.compiled_key()] {
            if let Some(j) = claimed.insert(
                (pack.clone(), r.claim_id().to_owned(), spelling.to_owned()),
                i,
            ) && j != i
            {
                non_invertible.push(format!(
                    "records {} and {} both name {}/{} under {spelling:?}",
                    records[j].id(),
                    r.id(),
                    pack.pack_id,
                    r.claim_id()
                ));
            }
        }
        let matches = packs
            .iter()
            .filter(|p| p.reference == pack)
            .flat_map(|p| p.rows.iter())
            .filter(|row| row.claim_id == r.claim_id() && row.key == r.source_key())
            .count();
        if matches != 1 {
            non_invertible.push(format!(
                "record {} matches {matches} rows of the packs read",
                r.id()
            ));
        }
    }
    let mut unstated_anchors = Vec::new();
    for r in records.iter().filter(|r| r.anchor_eligible()) {
        let legacy = r.target_key() == LEGACY_TG
            || keys
                .get(r.target_key())
                .is_some_and(|k| k.anchor() == AnchorRole::Never);
        if r.method_family() == MethodFamily::Unstated || legacy {
            unstated_anchors.push(format!(
                "record {} marks {}/{} anchor-eligible on a method-unstated row",
                r.id(),
                r.pack().pack_id(),
                r.claim_id()
            ));
        }
    }
    let fired = !non_invertible.is_empty() || !unstated_anchors.is_empty();
    KillId01 {
        status: KillStatus::measured(fired),
        non_invertible,
        unstated_anchors,
    }
}

/// The re-key behind KILL-ID-01.
#[derive(Clone, Debug)]
pub enum RekeyOutcome {
    /// The kill did not fire; the view is the re-keyed packs.
    Applied { view: RekeyView, kill: KillId01 },
    /// The kill fired: the re-key is blocked, and Tg rows are served only through the legacy key (the rows the
    /// source already spells `glass_transition_temperature`), with the fallback recorded in `kill.status`.
    Blocked {
        kill: KillId01,
        legacy_rows: Vec<(UpstreamPackRef, SourceRow)>,
    },
}

/// Evaluate KILL-ID-01, then re-key only when it did not fire.
pub fn rekey_gated(
    records: Vec<Rekey>,
    keys: &KeyRegistry,
    packs: &[SourcePack],
) -> Result<RekeyOutcome> {
    let kill = evaluate_kill_id_01(&records, keys, packs);
    if kill.status.fired() {
        let legacy_rows = packs
            .iter()
            .flat_map(|p| {
                p.rows
                    .iter()
                    .filter(|r| r.key == LEGACY_TG || r.key == LEGACY_TG_COMPILED)
                    .map(|r| (p.reference.clone(), r.clone()))
            })
            .collect();
        return Ok(RekeyOutcome::Blocked { kill, legacy_rows });
    }
    let view = Rekeyer::new(records, keys)?.read(packs)?;
    Ok(RekeyOutcome::Applied { view, kill })
}

/// A record set under its `data/chemreg` store seal (BD-055.06).
#[derive(Clone, Debug)]
pub struct SealedRekeys {
    store: RecordStore,
    seal: StoreSeal,
    rekeyer: Rekeyer,
}

impl SealedRekeys {
    /// Validate and index `records`, store them content-addressed and seal the store.
    pub fn seal(records: Vec<Rekey>, keys: &KeyRegistry) -> Result<Self> {
        let mut store = RecordStore::new();
        for r in &records {
            store.insert(r).map_err(|e| {
                rekey_refusal(
                    format!("record {}: {e}", r.id()),
                    "records are content-addressed and never overwritten",
                )
            })?;
        }
        let seal = store.seal();
        let rekeyer = Rekeyer::new(records, keys)?;
        Ok(Self {
            store,
            seal,
            rekeyer,
        })
    }

    /// [`SealedRekeys::seal`], refusing a record set whose seal is not `expected`.
    pub fn open(records: Vec<Rekey>, keys: &KeyRegistry, expected: &StoreSeal) -> Result<Self> {
        let sealed = Self::seal(records, keys)?;
        if sealed.seal != *expected {
            return Err(Refusal::new(
                Rule::OutsideSeal,
                format!(
                    "the rekey.v1 records seal to b3:{}, not the expected b3:{}",
                    sealed.seal.to_hex(),
                    expected.to_hex()
                ),
                "resolve only under the seal the records were committed with (BD-056)",
            ));
        }
        Ok(sealed)
    }

    pub fn store_seal(&self) -> StoreSeal {
        self.seal
    }

    pub fn rekeyer(&self) -> &Rekeyer {
        &self.rekeyer
    }

    /// Resolve one row under the seal: its sealed record re-keys it, and the inverse gives back the row's bytes, claim
    /// id and original key. A row no sealed record names does not resolve.
    pub fn resolve(&self, pack: &SourcePack, claim_id: &str) -> Result<RekeyedClaim> {
        let row = pack.row(claim_id).ok_or_else(|| {
            rekey_refusal(
                format!("{} has no claim {claim_id}", pack.reference.pack_id),
                "name a claim the pinned pack holds",
            )
        })?;
        let record = self
            .rekeyer
            .lookup(&pack.reference, claim_id, &row.key)
            .filter(|r| self.store.contains(&r.id()))
            .ok_or_else(|| {
                Refusal::new(
                    Rule::OutsideSeal,
                    format!(
                        "no sealed rekey.v1 record re-keys {}/{claim_id} under {:?} (seal b3:{})",
                        pack.reference.pack_id,
                        row.key,
                        self.seal.to_hex()
                    ),
                    "add a reviewed record to data/chemreg/rekey/ and reseal (BD-056)",
                )
            })?;
        let claim = self.rekeyer.claim(pack, row, record)?;
        let (preimage, back) = self
            .rekeyer
            .inverse_row(&claim.image(), std::slice::from_ref(pack))?;
        if preimage.claim_id != claim_id || preimage.original_key != row.key || back != row {
            return Err(rekey_refusal(
                format!(
                    "{}/{claim_id}: the inverse does not reproduce the row",
                    pack.reference.pack_id
                ),
                "block the re-key (KILL-ID-01)",
            ));
        }
        Ok(claim)
    }
}
