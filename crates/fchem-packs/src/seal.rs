//! The corpus seal (plan §32.8, §38.8; NL-04; INV-DATA-06).
//!
//! `CorpusSeal` is BLAKE3 (domain `org.franken-chemistry.packs.corpus-seal.v1`) over the tuples
//! `(pack_id, content_hash, composite_manifest_digest, kind, origin, role, wire_version)` sorted by pack id.
//! `content_hash` is the plain BLAKE3 of the compiled pack bytes (`pack.bin`); fs-matdb's own domain hash is bound
//! too, inside the composite (`compiled_hash`). The composite digest is recomputed from the part bytes on disk, so a
//! changed byte in any part (a re-tiered `rights_ext`, a changed uncertainty extension) changes the seal.
//!
//! Each partition has its own seal: `data/chemdb/SEAL`, `data/chemdb/models/SEAL`, `data/chemdb/sharealike/SEAL`.
//!
//! [`receipt`] is the `check-corpus-licenses` receipt guard on the seal write (§33.6; BD-056.04); [`record`] the BD-056
//! seal record and its digest check (BD-056.05).

pub mod receipt;
pub mod record;

use crate::emit::COMPILED_FILE;
use crate::emit::material_tsv::{self, MANIFEST_FILE, TsvFiles};
use crate::licence::{FactsCap, LicenseTier, check_co_pack};
use crate::lint::nl05::{ProvenanceChain, ProvenanceExt, chain_findings};
use crate::lint::{ClaimLine, LintReport, Registry, Subject, check_family_role};
use crate::pack::compiled::{CompiledPack, cited_document};
use crate::pack::{
    COMPOSITE_FILE, CompositeManifest, EXTENSIONS, PackId, PackKind, PackRole, RightsExt, b3,
    frame, hex,
};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const SEAL_FILE: &str = "SEAL";
const SEAL_SCHEMA: &str = "fchem.corpus-seal.v1";
const SEAL_DOMAIN: &str = "org.franken-chemistry.packs.corpus-seal.v1";

/// A sealed partition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Partition {
    /// `data/chemdb/`: T-OPEN and T-FACTS observation and reference packs.
    Root,
    /// `data/chemdb/models/`: calibrated cards (`origin = Calibrated`, `role = calibrated-model`).
    Models,
    /// `data/chemdb/sharealike/`: T-SHAREALIKE packs, sealed apart.
    ShareAlike,
    /// `data/inferred/`: role-bound `LatentStateInference` records (`role = latent-state`; BD-557.04).
    Inferred,
}

impl Partition {
    pub const fn relative_dir(self) -> &'static str {
        match self {
            Self::Root => "data/chemdb",
            Self::Models => "data/chemdb/models",
            Self::ShareAlike => "data/chemdb/sharealike",
            Self::Inferred => "data/inferred",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Root, Self::Models, Self::ShareAlike, Self::Inferred]
            .into_iter()
            .find(|p| p.relative_dir() == text)
    }

    /// Sub-partitions that live inside this one's directory and are skipped by its scan.
    fn nested(self) -> &'static [&'static str] {
        match self {
            Self::Root => &["models", "sharealike"],
            _ => &[],
        }
    }
}

/// One sealed tuple.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealEntry {
    pub pack_id: PackId,
    pub content_hash: [u8; 32],
    pub composite_digest: [u8; 32],
    pub kind: String,
    pub origin: String,
    pub role: String,
    pub wire_version: u32,
}

/// A verified pack inside a partition.
#[derive(Clone, Debug)]
pub struct SealedPack {
    pub dir: PathBuf,
    pub composite: CompositeManifest,
    pub rights: RightsExt,
    pub entry: SealEntry,
    /// Claims per source document (the compiled pack's provenance source), for the T-FACTS cap. A model card counts
    /// each of its parameters against the document it cites.
    pub claims_per_source: BTreeMap<String, usize>,
    /// Every compiled claim, in fs-matdb's claim order. A constitutive pack holds model cards and no claims.
    pub claims: Vec<SealedClaim>,
    /// The chains of the pack's `provenance_ext`; none when it has no readable one, so no document is shown.
    pub provenance: Vec<ProvenanceChain>,
}

/// One compiled claim: which property it is, and whether it states an uncertainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedClaim {
    pub property: String,
    pub stated: bool,
}

impl SealedPack {
    /// Return the source and the property mapping whose bytes agreed with the
    /// compiled claims at scan time. Do not follow a filename from a reread manifest.
    pub(crate) fn material_source(&self) -> Result<(material_tsv::Manifest, String)> {
        let read_part = |role: &str| {
            let part = self
                .composite
                .parts
                .iter()
                .find(|p| p.name == role)
                .ok_or_else(|| layout(format!("{}: missing {role}", self.entry.pack_id)))?;
            let bytes = std::fs::read(self.dir.join(&part.file))
                .map_err(|e| Refusal::io("read sealed material", &e))?;
            if b3(&bytes) != part.digest {
                return Err(layout(format!(
                    "{}: {} changed after the corpus scan",
                    self.entry.pack_id, part.file
                )));
            }
            Ok(bytes)
        };
        let manifest = material_tsv::parse_manifest(
            &read_part("manifest")?,
            PackKind::MaterialTsvV1.as_str(),
        )?;
        let source = String::from_utf8(read_part("source")?)
            .map_err(|_| layout(format!("{}: invalid source text", self.entry.pack_id)))?;
        Ok((manifest, source))
    }

    /// The BLAKE3 of every document that all the pack's provenance chains pass through, as root or step. A document
    /// that only some chains name is left out: the other chains' values come from somewhere else.
    pub fn documents(&self) -> Vec<[u8; 32]> {
        let records = |chain: &ProvenanceChain| -> Vec<[u8; 32]> {
            let root = chain.root.iter().map(|root| root.record);
            root.chain(chain.steps.iter().map(|step| step.record))
                .collect()
        };
        let Some((first, rest)) = self.provenance.split_first() else {
            return Vec::new();
        };
        let mut shared = records(first);
        for chain in rest {
            let named = records(chain);
            shared.retain(|record| named.contains(record));
        }
        shared
    }
}

/// A scanned, verified partition and its seal.
#[derive(Clone, Debug)]
pub struct SealedCorpus {
    pub partition: Partition,
    pub root: PathBuf,
    pub packs: BTreeMap<PackId, SealedPack>,
    pub digest: [u8; 32],
}

fn layout(why: String) -> Refusal {
    Refusal::new(
        Rule::CorpusLayout,
        why,
        "a partition holds only fchem pack directories written by fchem-pack emit, and its SEAL",
    )
}

/// Open and verify one pack directory.
pub fn open_pack(dir: &Path) -> Result<SealedPack> {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let composite_bytes = std::fs::read(dir.join(COMPOSITE_FILE))
        .map_err(|_| layout(format!("{} has no COMPOSITE", dir.display())))?;
    let composite_text =
        String::from_utf8(composite_bytes).map_err(|_| layout("COMPOSITE is not UTF-8".into()))?;
    let composite = CompositeManifest::parse(&composite_text)?;
    if composite.pack_id.as_str() != name {
        return Err(layout(format!(
            "directory {name} holds pack {}",
            composite.pack_id
        )));
    }
    let mut listed = BTreeSet::from([COMPOSITE_FILE]);
    for part in &composite.parts {
        if !listed.insert(part.file.as_str()) {
            return Err(layout(format!("{name}: multiple roles for {}", part.file)));
        }
        if (part.name == "compiled" && part.file != COMPILED_FILE)
            || (composite.kind == PackKind::MaterialTsvV1
                && part.name == "manifest"
                && part.file != MANIFEST_FILE)
        {
            return Err(layout(format!(
                "{name}: unexpected file {} for {}",
                part.file, part.name
            )));
        }
    }
    let entries = std::fs::read_dir(dir).map_err(|e| Refusal::io("list pack directory", &e))?;
    for entry in entries {
        let entry = entry.map_err(|e| Refusal::io("list pack directory", &e))?;
        let file = entry.file_name().to_string_lossy().into_owned();
        if !listed.contains(&file.as_str()) {
            return Err(layout(format!("{name}/{file} is not listed in COMPOSITE")));
        }
    }
    let mut digests = Vec::new();
    let mut compiled = None;
    let mut material = TsvFiles::default();
    let mut rights = None;
    let mut provenance = Vec::new();
    for part in &composite.parts {
        let bytes = std::fs::read(dir.join(&part.file));
        let is_ext = EXTENSIONS.contains(&part.name.as_str());
        let bytes = match bytes {
            Ok(bytes) => bytes,
            Err(_) if is_ext => {
                return Err(Refusal::new(
                    Rule::ExtensionMissing,
                    format!("{name}: mandatory extension {} is absent", part.name),
                    "re-emit the pack with its extensions; never drop one after sealing",
                ));
            }
            Err(_) => return Err(layout(format!("{name}: part {} is absent", part.name))),
        };
        let digest = b3(&bytes);
        if digest != part.digest {
            if is_ext {
                return Err(Refusal::new(
                    Rule::ExtensionMissing,
                    format!(
                        "{name}: extension {} does not match its recorded digest",
                        part.name
                    ),
                    "re-emit the pack; an edited extension is a new pack revision",
                ));
            }
            return Err(layout(format!(
                "{name}: part {} does not match its recorded digest",
                part.name
            )));
        }
        digests.push(digest);
        if part.name == "compiled" {
            compiled = Some(bytes);
        } else if composite.kind == PackKind::MaterialTsvV1
            && matches!(part.name.as_str(), "manifest" | "source")
        {
            material.files.insert(part.file.clone(), bytes);
        } else if part.name == "rights_ext" {
            let text =
                String::from_utf8(bytes).map_err(|_| layout("rights_ext is not UTF-8".into()))?;
            rights = Some(RightsExt::parse(&text)?);
        } else if part.name == "provenance_ext" {
            // The lint refuses a malformed extension; here it only means that no document is shown.
            provenance = std::str::from_utf8(&bytes)
                .ok()
                .and_then(|text| ProvenanceExt::parse(text).ok())
                .map_or_else(Vec::new, |ext| ext.chains);
        }
    }
    let compiled = compiled.ok_or_else(|| layout(format!("{name}: no {COMPILED_FILE}")))?;
    let rights = rights.ok_or_else(|| layout(format!("{name}: no rights_ext")))?;
    let pack = CompiledPack::from_bytes_verified(
        composite.kind,
        fs_blake3::ContentHash(composite.compiled_hash),
        &compiled,
    )
    .map_err(|e| layout(format!("{name}: compiled pack does not verify: {e}")))?;
    if composite.kind == PackKind::MaterialTsvV1 {
        // The tripwire uses specimen and method labels from the source, while the
        // corpus census uses compiled claims. Independently valid files must agree.
        let from_source = material_tsv::read(&material)
            .map_err(|e| layout(format!("{name}: invalid material source: {e}")))?;
        if from_source.header.pack_id != name || from_source.pack.to_bytes() != compiled {
            return Err(layout(format!(
                "{name}: material source does not reproduce the declared pack and {COMPILED_FILE}"
            )));
        }
    }
    // A pack can arrive without passing our emitter. Check the provenance
    // read under these digests, without reopening any path between checks.
    if composite.role == PackRole::LatentState {
        let claims = ClaimLine::from_compiled(&pack);
        if let Some((_, refusal)) = chain_findings(&name, &provenance, Some(&claims), true)
            .into_iter()
            .next()
        {
            return Err(refusal);
        }
    }
    let mut claims_per_source = BTreeMap::new();
    let mut claims = Vec::new();
    match &pack {
        CompiledPack::Claims(pack) => {
            for (_, claim) in pack.claims().claims_ordered() {
                claims.push(SealedClaim {
                    property: claim.key.name().to_owned(),
                    stated: claim.uncertainty != fs_matdb::UncertaintyModel::Unstated,
                });
                *claims_per_source
                    .entry(claim.provenance.source.clone())
                    .or_insert(0) += 1;
            }
        }
        CompiledPack::Models(cards) => {
            for card in cards {
                *claims_per_source
                    .entry(cited_document(&card.provenance.source).to_owned())
                    .or_insert(0) += card.parameters.len();
            }
        }
    }
    let entry = SealEntry {
        pack_id: composite.pack_id.clone(),
        content_hash: b3(&compiled),
        composite_digest: composite.digest_with(&digests),
        kind: composite.kind.as_str().to_owned(),
        origin: composite.origin.as_str().to_owned(),
        role: composite.role.as_str().to_owned(),
        wire_version: composite.wire_version,
    };
    Ok(SealedPack {
        dir: dir.to_path_buf(),
        composite,
        rights,
        entry,
        claims_per_source,
        claims,
        provenance,
    })
}

/// The seal digest over sorted entries.
pub fn seal_digest<'a>(entries: impl IntoIterator<Item = &'a SealEntry>) -> [u8; 32] {
    let mut sorted: Vec<&SealEntry> = entries.into_iter().collect();
    sorted.sort_by(|a, b| a.pack_id.cmp(&b.pack_id));
    let mut payload = Vec::new();
    frame(&mut payload, &(sorted.len() as u64).to_le_bytes());
    for e in sorted {
        frame(&mut payload, e.pack_id.as_str().as_bytes());
        frame(&mut payload, &e.content_hash);
        frame(&mut payload, &e.composite_digest);
        frame(&mut payload, e.kind.as_bytes());
        frame(&mut payload, e.origin.as_bytes());
        frame(&mut payload, e.role.as_bytes());
        frame(&mut payload, &e.wire_version.to_le_bytes());
    }
    *fs_blake3::hash_domain(SEAL_DOMAIN, &payload).as_bytes()
}

/// The rules one pack must meet to sit in `partition`. [`SealedCorpus::scan`] refuses a whole partition over one pack
/// that breaks any of them, so a placement checks the same rules before it writes. The co-pack and T-FACTS rules need
/// the partition's other packs and stay with the scan.
pub fn check_pack_in(
    partition: Partition,
    composite: &CompositeManifest,
    tier: LicenseTier,
) -> Result<()> {
    let id = &composite.pack_id;
    let role = composite.role;
    if tier == LicenseTier::QuarantinedNoRedistribute {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            format!("{id} is T-QUARANTINE inside {}", partition.relative_dir()),
            "move it to quarantine/ through the quarantine store; quarantined bytes never enter git",
        ));
    }
    if (tier == LicenseTier::ShareAlikeIsolated) != (partition == Partition::ShareAlike) {
        return Err(Refusal::new(
            Rule::CoPack,
            format!("{id} ({tier}) is in {}", partition.relative_dir()),
            "T-SHAREALIKE packs live only under data/chemdb/sharealike/ with their own seal",
        ));
    }
    check_family_role(composite.kind, role)?;
    if (role == PackRole::CalibratedModel) != (partition == Partition::Models) {
        return Err(Refusal::new(
            Rule::RoleDestination,
            format!(
                "{id} ({}) is in {}",
                role.as_str(),
                partition.relative_dir()
            ),
            "calibrated cards live only under data/chemdb/models/; observations never do",
        ));
    }
    if partition == Partition::Models
        && composite.origin != fchem_claim::origin::OriginClass::Calibrated
    {
        return Err(Refusal::new(
            Rule::RoleDestination,
            format!(
                "{id} in data/chemdb/models/ has origin {}, expected calibrated",
                composite.origin.as_str()
            ),
            "data/chemdb/models/ binds origin = Calibrated and role = calibrated-model in its seal",
        ));
    }
    if (role == PackRole::LatentState) != (partition == Partition::Inferred) {
        return Err(Refusal::new(
            Rule::RoleDestination,
            format!(
                "{id} ({}) is in {}",
                role.as_str(),
                partition.relative_dir()
            ),
            "role-bound latent-state records live only under data/inferred/; observations never do",
        ));
    }
    Ok(())
}

impl SealedCorpus {
    /// Scan and verify a partition directory. A missing directory is an empty partition; missing means nothing is
    /// there (`NotFound`). A dangling symlink, or a directory that cannot be stat'ed or listed, refuses: read as
    /// missing, it would scan as an empty partition whose absent SEAL "agrees" (fail closed).
    pub fn scan(root: &Path, partition: Partition) -> Result<Self> {
        let mut packs = BTreeMap::new();
        let list =
            |e: &std::io::Error| Refusal::io(&format!("list partition {}", root.display()), e);
        let present = match std::fs::symlink_metadata(root) {
            Ok(_) => true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(list(&e)),
        };
        if present {
            let entries = std::fs::read_dir(root).map_err(|e| list(&e))?;
            let mut names: Vec<(String, bool)> = Vec::new();
            for entry in entries {
                let entry = entry.map_err(|e| list(&e))?;
                let is_dir = entry
                    .file_type()
                    .map_err(|e| Refusal::io("stat", &e))?
                    .is_dir();
                names.push((entry.file_name().to_string_lossy().into_owned(), is_dir));
            }
            names.sort();
            for (name, is_dir) in names {
                if !is_dir {
                    if name == SEAL_FILE {
                        continue;
                    }
                    return Err(layout(format!(
                        "{} holds a stray file {name}",
                        partition.relative_dir()
                    )));
                }
                if partition.nested().contains(&name.as_str()) {
                    continue;
                }
                let id = PackId::parse(&name)?;
                packs.insert(id, open_pack(&root.join(&name))?);
            }
        }
        let corpus = Self {
            partition,
            root: root.to_path_buf(),
            digest: seal_digest(packs.values().map(|p: &SealedPack| &p.entry)),
            packs,
        };
        corpus.check_rules()?;
        Ok(corpus)
    }

    /// Partition rules: tier placement, co-pack, role destination, and the T-FACTS cap across the partition.
    fn check_rules(&self) -> Result<()> {
        check_co_pack(self.packs.values().map(|p| p.rights.tier))?;
        let mut cap = FactsCap::new();
        for pack in self.packs.values() {
            let tier = pack.rights.tier;
            check_pack_in(self.partition, &pack.composite, tier)?;
            if tier == LicenseTier::AttributedFactsBounded {
                for (source, n) in &pack.claims_per_source {
                    cap.admit(source, *n)?;
                }
            }
        }
        Ok(())
    }

    /// The SEAL file text.
    pub fn seal_text(&self) -> String {
        let mut out = format!(
            "{SEAL_SCHEMA}\npartition\t{}\npacks\t{}\n",
            self.partition.relative_dir(),
            self.packs.len()
        );
        for p in self.packs.values() {
            let e = &p.entry;
            out.push_str(&format!(
                "pack\t{}\t{}\t{}\t{}\t{}\tb3:{}\tb3:{}\n",
                e.pack_id,
                e.kind,
                e.origin,
                e.role,
                e.wire_version,
                hex(&e.content_hash),
                hex(&e.composite_digest)
            ));
        }
        out.push_str(&format!("seal\tb3:{}\n", hex(&self.digest)));
        out
    }

    /// Compare the partition's SEAL file with the scan. A missing SEAL is accepted only for an empty partition.
    pub fn check_seal_file(&self) -> Result<()> {
        let path = self.root.join(SEAL_FILE);
        match std::fs::read_to_string(&path) {
            Ok(text) if text == self.seal_text() => Ok(()),
            Ok(_) => Err(Refusal::new(
                Rule::CorpusLayout,
                format!("{} disagrees with the packs on disk", path.display()),
                "run fchem-pack seal --write after an append; never edit a sealed pack",
            )),
            Err(_) if self.packs.is_empty() => Ok(()),
            Err(_) => Err(Refusal::new(
                Rule::CorpusLayout,
                format!("{} is missing for a non-empty partition", path.display()),
                "run fchem-pack seal --write",
            )),
        }
    }

    /// The no-laundering lint over every pack in the partition, read from disk at its partition (BD-053.01).
    pub fn lint(&self, registry: &Registry) -> Result<Vec<LintReport>> {
        let target = crate::lint::placement_target(&self.root)?;
        self.packs
            .values()
            .map(|p| {
                Subject::from_dir(&p.dir).map(|s| registry.run(&s.with_target(target.clone())))
            })
            .collect()
    }

    /// Write the SEAL file, after the no-laundering lint passes on every pack (a finding blocks the seal).
    pub fn write_seal_file(&self) -> Result<PathBuf> {
        // An empty partition has no pack on which NL-01 or NL-03 can run.
        let target = crate::lint::placement_target(&self.root)?;
        crate::lint::check_not_frankensim(&target)?;
        crate::lint::check_inference_target(
            &target,
            self.partition == Partition::Inferred,
            self.partition.relative_dir(),
        )?;
        for report in self.lint(&Registry::standard())? {
            report.into_result()?;
        }
        let path = self.root.join(SEAL_FILE);
        std::fs::create_dir_all(&self.root).map_err(|e| Refusal::io("create partition", &e))?;
        std::fs::write(&path, self.seal_text()).map_err(|e| Refusal::io("write SEAL", &e))?;
        Ok(path)
    }

    /// Resolve a card's pack id to a sealed pack (§38.8: a card outside the seal does not resolve).
    pub fn resolve(&self, pack_id: &str) -> Result<&SealedPack> {
        PackId::parse(pack_id)
            .ok()
            .and_then(|id| self.packs.get(&id))
            .ok_or_else(|| {
                Refusal::new(
                    Rule::OutsideSeal,
                    format!(
                        "{pack_id} is not sealed in {}",
                        self.partition.relative_dir()
                    ),
                    "emit and place the pack, then reseal; a card cites only sealed packs",
                )
            })
    }
}
